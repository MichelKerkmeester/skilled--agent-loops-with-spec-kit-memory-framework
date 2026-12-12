// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Runner
// ───────────────────────────────────────────────────────────────────
//
// Runs one bot once, in a fixed order: approval, disable and completed switches, needs-you
// hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result.
// An unattended run (scheduled, queued or a resume) runs only a definition and
// config whose hashes an operator approved, so a run that edited either file
// cannot change what the next unattended run does; a manual run approves them.
// Every stop before dispatch is a refusal with a named cause, never a run
// failure, so a scheduler or queue can tell "did not start" from "broke".
// The lease is the deep-loop loop lock, keyed by bot, repository and spec
// target and never by a checkout path, and it is released on every exit
// path the process survives. A run killed outright leaves a lease that the
// pid, start token, nonce and heartbeat rule reclaims, and only then, with the owner
// proved gone, is the killed run's record closed as unknown. A run whose
// child asks a question parks as a needs-you item and exits; no process
// waits for the answer. The run's one result event goes through the deep-loop
// append gateway, so a failed write is retried by re-sending the same event,
// never by dispatching the run again. A throw anywhere inside the run still
// ends in exactly one record, so no run can vanish without a trace. A bot
// that declares `isolation: worktree` gets its own tree just before dispatch,
// after every refusal but the executor's own; a refusal after the tree exists
// finishes it, or returns a resumed tree to waiting, before its record. The tree
// is removed or kept before the terminal record, so the record and the notice
// both say which. Delivery starts only once the terminal record is written,
// and a failed send never changes the run's outcome.
//
// Identity and the state root are resolved under `resolveEnv` when it is
// given, and the run itself (precheck, secret check, dispatch) uses `env`.
// A library caller that is not itself a launchd-started job passes the job's
// environment from the installer's `jobEnv` as `resolveEnv`, so the run
// lands where the scheduled job would, whatever the calling shell sets.

import { spawn, spawnSync } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { appendFileSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, relative } from 'node:path';

import { writeStateAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import {
  acquireLoopLock,
  ownerAlive,
  processStartToken,
  refreshLoopLockInPlace,
  releaseLoopLock,
} from '../../../system-deep-loop/runtime/lib/deep-loop/loop-lock.js';
import { classifyAction, clipAction, declaredKinds, grantKinds, mentionedKinds, wordKind } from './action-kind.js';
import { resolveActor } from './actor.js';
import { decideApproval } from './approval-ladder.js';
import { approveDefinition, checkApproval, digestOf } from './approval.js';
import { resolveApps, restoreTreeUtcpConfig, UTCP_CONFIG_NAME, writeRunUtcpConfig } from './apps.js';
import { CHAT_SOURCE } from './conversation.js';
import { definitionPath, parseDefinition, readAgentsFile } from './definition.js';
import { deliverRecord, resolveDeliveryEntries } from './delivery.js';
import {
  buildBotPrompt,
  checkoutLine,
  checkPromptBudget,
  collectAllKnownSecrets,
  commonEnv,
  DISPATCH_KILL_GRACE_MS,
  dispatchHeadless,
  finalAnswerText,
  findSecretLiteral,
  MIN_SECRET_LENGTH,
  parseDecisionMarker,
  harnessSessionArgs,
  harnessSessionHeld,
  parseNoUpdateMarker,
  parseRememberMarker,
  READ_ONLY_UNCONFINED,
  runsOutsideCheckout,
  sessionIdFor,
  VIBE_RUN_UNFINISHED,
  WORKING_PLACE_BRANCH_CLAUSE,
  WORKING_PLACE_FOLDER_MARKER,
  WORKING_PLACE_PREFIX,
  workingPlaceLine,
} from './dispatch.js';
import { resolveIdentity } from './identity.js';
import { checkoutBranch, createBotWorktree, finishBotWorktree, inspectWorktree, reopenBotWorktree } from './isolation.js';
import { MEMORY_PROPOSALS_BOT_ID } from './label.js';
import { botMemoryFile, collapseText, MEMORY_LIMITS, MEMORY_TYPES, readMemoryFile, renderMemoryBlock, sharedMemoryFile } from './memory.js';
import { answerByGrant, buildResumedPrompt, checkStandingGrant, holdForBot, itemAwaitingResume, needsYouExpiry, needsYouState, readNeedsYouItem, writeNeedsYouItem } from './needs-you.js';
import { SCHEDULED_FIRE_ENV } from './plist-render.js';
import { validatePosture } from './posture.js';
import { readRepoConfig } from './repo-config.js';
import { enqueueRequest } from './request-queue.js';
import { buildRequest } from './request-record.js';
import { openResultLedger, resultEventKey, sendResultEvent } from './result-ledger.js';
import { checkShellIdentity, EXIT_CODES, REFUSAL_CAUSES, resolveBotContext } from './run-context.js';
import { disabledCause, evaluateFatigue, failureStreak, raiseFailureNotice, readRoutineState, recordLastRun, recordUntilOutcome, streakWasTold } from './routine-state.js';
import { cronExpressions } from './routine.js';
import { AWAITING_DECISION, POSTCHECK_FAILED, PROVIDER_UNAVAILABLE, readRunRecord, RESULT_EVENT_UNRECORDED, STALLED, STOPPED_BY_OPERATOR, streakExempt, writeRunRecord } from './run-record.js';
import { readStopRequest, settleRunChild, stopFile } from './run-control.js';
import { createSecretMatcher } from './secret-matcher.js';
import { resolveSecret, secretEnvKey } from './secrets.js';
import { loadSkills, renderSkillsPrompt, resolveSkillPins } from './skills.js';
import { HELD_SLOT_REASON, recordScheduledFire } from './slot-accounting.js';
import {
  ensureIdentityState,
  generationStampFile,
  identityStatePaths,
  installFile,
  isSafeSegment,
  lastCursorLine,
  readBotCursor,
  receiptFolder,
  recordFile,
  resolveRunFolder,
  sharedStatePaths,
  STATE_DIR_MODE,
  userStateRoot,
  writeBotCursor,
  writeGenerationStamp,
} from './state-root.js';
import { readSwitch, setSwitch } from './switches.js';

import type { ExecutorKind } from '../../../system-deep-loop/runtime/lib/deep-loop/executor-config.js';
import type { AgentsFile, BotDefinition, Delivery } from './definition.js';
import type { DeliverySenders } from './delivery.js';
import type { CommandBuilder, DispatchOutcome, KnownSecrets, SessionPhase, WorkingPlace } from './dispatch.js';
import type { InjectionWarning } from './injection-scan.js';
import type { RunChild } from './run-control.js';
import type { BotWorktree } from './isolation.js';
import type { MemoryType } from './memory.js';
import type { NeedsYouItem } from './needs-you.js';
import type { RepoConfig, Result } from './repo-config.js';
import type { BotContext, RefusalCause } from './run-context.js';
import type { EvidenceLocations, FailureClass, HarnessSession, HeldSlot, HonoredPosture, PostRunCause, RequestGrant, RunRecord, SkippedSlotSummary, UntilObservation, WorktreeEvidence } from './run-record.js';
import type { LoadedSkill } from './skills.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

const requireCjs = createRequire(import.meta.url);

const lifecycleTaxonomy = requireCjs('../../../system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs') as {
  STOP_REASONS: Record<string, string>;
};
const observability = requireCjs('../../../system-deep-loop/runtime/lib/deep-loop/observability-events.cjs') as {
  appendObservabilityEvent: (path: string, payload: Record<string, unknown>, meta?: Record<string, unknown>) => unknown;
};

const STOP = lifecycleTaxonomy.STOP_REASONS;

// The exit codes, the refusal causes and the bot context are named in run-context, so a verb that
// only reads loads them without the runner. They stay exported here for the callers that already
// read them from the runner.
export { checkShellIdentity, EXIT_CODES, REFUSAL_CAUSES, resolveBotContext };
export { POSTCHECK_FAILED };
export type { BotContext, RefusalCause };

/** The text a precheck prints to signal a silent refusal. */
export const PRECHECK_SILENT_MARKER = '[SILENT]';

const PRECHECK_TIMEOUT_MS = 60_000;
/** How long a timed-out precheck's group has to exit on SIGTERM before SIGKILL. */
const PRECHECK_KILL_GRACE_MS = 2_000;
/**
 * The lease a run holds lives this long past its last heartbeat, and reads as
 * stale after twice that. The dispatch no longer blocks the event loop, so the
 * heartbeat keeps a live run's lease fresh, and the TTL only has to outlast the
 * longest synchronous step a run takes outside the dispatch: a worktree create
 * of up to 120 seconds plus its git calls.
 */
const LEASE_HEARTBEAT_TTL_MS = 10 * 60_000;
/** How often a run refreshes its lease. */
const LEASE_HEARTBEAT_INTERVAL_MS = 15_000;
const MINUTE_MS = 60_000;
const WORKFLOW = 'system-skilled-bots';
/** Failed exits whose record keeps the dispatch's detail, because the reason alone does not say what happened. */
const DETAILED_EXITS: ReadonlySet<string> = new Set([PROVIDER_UNAVAILABLE, STOPPED_BY_OPERATOR, STALLED]);
/** How often a run's control timer reads its stop request and its output log. */
const CONTROL_POLL_MS = 1_000;

/**
 * A manual run, a run drained from the request queue, the run that resumes
 * a parked one after its answer, or a fire of an installed schedule. A queued
 * run carries its request's join fields so the runner writes them in the
 * run's one record. A scheduled fire names its schedule, and its slot is
 * accounted before anything else can refuse it.
 */
export type RunRequest =
  | { kind: 'manual' }
  | {
      kind: 'queued';
      requestId: string;
      source: string;
      firedSlot: string | null;
      prompt: string;
      /** The request's reply target, `<channel>:<chatId>`, so a chat-started run answers the chat that asked. */
      delivery?: string | null;
      /** The conversation a chat message belongs to, so a run that parks names it on its item. */
      conversationId?: string | null;
      /** The idempotency key of the queued request, written on the record so a run names the event that started it. */
      eventKey?: string | null;
      /**
       * Present only when the request is run again as a recovery: the run a dead drain had started
       * for it, or null when the evidence named no run.
       */
      recoveryOf?: string | null;
      /** The injection rules the request text tripped at enqueue, written on the record. Absent when it tripped none. */
      injectionWarnings?: InjectionWarning[];
    }
  | {
      kind: 'resume';
      requestId: string;
      itemId: string;
      /** The conversation the parked run came from, stamped on the resume request by the answer. */
      conversationId?: string | null;
      /** The chat the parked run answers, carried from its item, so the resumed run tells that chat alone. */
      delivery?: string | null;
      /** The chat message the parked run answers, carried to the item a resumed run that parks again writes. */
      askedMessageId?: string | null;
    }
  | { kind: 'scheduled'; scheduleIndex: number; firedAt?: Date };

/** The dispatch source a scheduled fire records. */
export const SCHEDULE_SOURCE = 'schedule';

/** The source of a request a routine queues to continue an unmet until, keyed `continue:<first run>:<count>:<previous run>`. */
export const CONTINUE_SOURCE = 'continue';

/** The series a continuation request belongs to, read from its key, or null for any other key. */
function parseContinueKey(key: string | null | undefined): { root: string; count: number; previous: string } | null {
  if (typeof key !== 'string') return null;
  const parts = key.split(':');
  if (parts.length !== 4 || parts[0] !== CONTINUE_SOURCE) return null;
  const count = Number(parts[2]);
  if (!Number.isInteger(count) || count < 1 || !isSafeSegment(parts[1] as string) || !isSafeSegment(parts[3] as string)) return null;
  return { root: parts[1] as string, count, previous: parts[3] as string };
}

/** The variable a bot with `cursor: true` reads the cursor its last completed run printed from. Absent when no completed run printed one. */
export const CURSOR_ENV = 'SKILLED_BOT_CURSOR';

/** The line that sets a queued request's own prompt apart from the bot body it follows. */
export { REQUEST_PROMPT_HEADER } from './dispatch.js';

/** The input one bot run is given. */
export interface RunBotInput {
  /** The repository checkout that holds `bots/`. */
  checkoutRoot: string;
  /** The Skilled tree whose gitignored `.state` holds run folders. */
  skilledTree: string;
  botId: string;
  env?: NodeJS.ProcessEnv;
  /** The environment identity and the state root are resolved under; defaults to `env`. */
  resolveEnv?: NodeJS.ProcessEnv;
  /** The name a person passed with --as. Absent means the pinned operator on a scheduled run, else the OS user. */
  actor?: string | null;
  request?: RunRequest;
  /** Replaces the deep-loop lineage command builder. */
  buildCommand?: CommandBuilder;
  /** Replaces the recursion guard's process-ancestry and lockfile reads. */
  guard?: { ancestryCmdlines?: string[]; statePaths?: string[] };
  /** How long one budget minute lasts; only tests shorten it. */
  minuteMs?: number;
  /** How long the precheck may run; only tests shorten it. */
  precheckTimeoutMs?: number;
  /** How often the run refreshes its lease; only tests shorten it. */
  leaseHeartbeatMs?: number;
  /** How often the run reads its stop request and its output log; only tests shorten it. */
  controlPollMs?: number;
  /** Replaces sk-git's worktree numbering script; only tests point it at a stub. */
  namingScript?: string;
  /** Replaces the real delivery channel senders; tests always pass stubs. */
  senders?: DeliverySenders;
}

/** The outcome of one run, which is a refusal, a failure, a completed run or a parked run. */
export type RunOutcome =
  | { kind: 'refused'; cause: RefusalCause; detail: string | null; runId: string | null; recordPath: string | null; itemId: string | null }
  | { kind: 'failed'; reason: string; class: FailureClass | null; runId: string; recordPath: string | null; recursionGuard: boolean }
  | {
      kind: 'completed';
      runId: string;
      recordPath: string | null;
      /** The final answer text, read from the copy the post-run scan already redacted, or null when none was read. */
      answer: string | null;
    }
  | { kind: 'awaiting-decision'; runId: string; recordPath: string | null; itemId: string };

/** What the lease side file holds, so a reclaimer can close a killed run's record. */
export interface LeaseSideFile {
  ownerPid: number;
  acquireNonce: string | null;
  seed: RecordSeed;
  /** The executor child once it is spawned, so a later process can tell whether it still works after this run died. */
  child?: RunChild;
}

/** The fields a run's record is built from. */
export interface RecordSeed {
  identity: string;
  checkoutRoot: string;
  botId: string;
  runId: string;
  definitionDigest: string;
  requestId: string | null;
  resumedItemId: string | null;
  /** Who the run is recorded as. Absent in a lease side file written before runs named anyone. */
  actor?: string | null;
  /** Who answered the item a resumed run continues. */
  answeredBy?: string | null;
  /** The grant the resumed item carried, written as one line on the resumed run's record. */
  grant?: RequestGrant | null;
  /** Absent in a lease side file written before queued runs carried a slot. */
  firedSlot?: string | null;
  /** The interrupted run of a recovery, null when unknown; absent on any other run. */
  recoveryOf?: string | null;
  /** The queued request's event key. Absent in a lease side file written before runs carried it. */
  eventKey?: string | null;
  /** The injection rules the queued request tripped. Absent when it tripped none. */
  injectionWarnings?: InjectionWarning[];
  source: string;
  dispatchedAt: string;
  declared: BotDefinition['budget'];
  posture: HonoredPosture;
  evidence: EvidenceLocations;
  /** The definition's delivery fields; null when the definition did not parse. */
  delivery?: Delivery | null;
  /** The request's reply target, null for a run no chat started. */
  replyTarget?: string | null;
  /** The bot's failure streak counting this run if it fails; absent when it was not counted. */
  failureStreak?: number | null;
  /** What a scheduled fire stood for; absent for every other run. */
  slot?: SlotFields | null;
  /** True once a completed run's answer printed the no-update marker. */
  noUpdate?: boolean;
  /** The harness session the child runs in, for a kind that names one. */
  harnessSession?: HarnessSession | null;
}

/** The slot fields a scheduled fire writes into its record. */
interface SlotFields {
  scheduledAt: string | null;
  latenessSeconds: number | null;
  latenessClass: string | null;
  skippedSlots: SkippedSlotSummary | null;
  heldSlot: HeldSlot | null;
}

// ───────────────────────────────────────────────────────────────────
// 2. CONTEXT & PATHS
// ───────────────────────────────────────────────────────────────────

// The path is named beside the parser, so the queue can read a definition without importing the runner, and it
// stays exported here for the callers that already read it from the runner.
export { definitionPath };

/**
 * This process's start token, read at most once: it cannot change for a live
 * process, so one `ps` call serves every lease the process takes.
 */
let ownToken: string | null | undefined;

function ownStartToken(): string | null {
  if (ownToken === undefined) ownToken = processStartToken(process.pid);
  return ownToken;
}

/**
 * The lease key: the workflow, the repository identity and the spec target.
 * It never holds a checkout or worktree path, so two checkouts of one
 * repository share one lease and a retry can never start a second tree.
 */
export function leaseKey(identity: string, botId: string, specFolder: string | null): string {
  return [WORKFLOW, identity.toLowerCase(), botId, specFolder ?? '-'].join('|');
}

/**
 * Refresh a run's lease heartbeat for this process. The refresh rewrites the
 * lease in place, so a drain or a scheduled fire for the same bot never finds
 * the lease missing while this run lives and starts a second run beside it.
 *
 * @returns True when the lease was refreshed, false when this process no longer holds it.
 */
export function refreshRunLease(lease: string, nonce: string | null, now: Date = new Date()): boolean {
  return refreshLoopLockInPlace(lease, process.pid, now, { ...(nonce !== null ? { acquireNonce: nonce } : {}), phase: 'running' });
}

/** The lease file of one key, under the user-level state root. */
export function leaseFile(stateRoot: string, identity: string, key: string): string {
  const digest = createHash('sha256').update(key).digest('hex').slice(0, 32);
  return join(identityStatePaths(stateRoot, identity).leases, `${digest}.lock`);
}

/**
 * The generation stamp lives with the state paths so delivery, which the
 * runner imports, can advance it too; it is re-exported here for the verbs
 * that already read it from the runner.
 */
export { generationStampFile, writeGenerationStamp };

/** A sortable, filename-safe run id. */
export function newRunId(now: Date = new Date()): string {
  const stamp = now.toISOString().replace(/[-:]/g, '').replace(/\.\d+Z$/, 'Z');
  return `${stamp}-${randomBytes(4).toString('hex')}`;
}

/** The exit code a CLI returns for an outcome. */
export function exitCodeFor(outcome: RunOutcome): number {
  switch (outcome.kind) {
    case 'completed':
      return EXIT_CODES.completed;
    case 'refused':
      return EXIT_CODES.refused;
    case 'awaiting-decision':
      return EXIT_CODES.awaitingDecision;
    case 'failed':
      return outcome.recursionGuard ? EXIT_CODES.recursionGuard : EXIT_CODES.runFailure;
  }
}

// ───────────────────────────────────────────────────────────────────
// 3. RECORDS
// ───────────────────────────────────────────────────────────────────

function evidenceFor(runFolder: string, receiptDir: string): EvidenceLocations {
  return {
    runFolder,
    ledgerDir: join(runFolder, 'ledger'),
    // Receipts record the command line, which holds the prompt for an argv
    // kind, so they live under the user-level state root, never in the run folder.
    receiptDir,
    observabilityStream: join(runFolder, 'observability.jsonl'),
    worktreePath: null,
    branch: null,
  };
}

function buildRecord(
  seed: RecordSeed,
  exit: RunRecord['exit'],
  extra: { leaseNonce: string | null; resultEventId: string | null; iterations: number | null; elapsedMs: number | null; until?: UntilObservation | null; postRunCauses?: PostRunCause[] },
): RunRecord {
  return {
    schemaVersion: 1,
    identity: {
      repository: seed.identity,
      repositoryPath: seed.checkoutRoot,
      botId: seed.botId,
      runId: seed.runId,
      definitionDigest: seed.definitionDigest,
    },
    request: {
      requestId: seed.requestId,
      leaseNonce: extra.leaseNonce,
      resultEventId: extra.resultEventId,
      firedSlot: seed.firedSlot ?? null,
      resumedItemId: seed.resumedItemId,
      eventKey: seed.eventKey ?? null,
      ...(seed.recoveryOf !== undefined ? { recoveryOf: seed.recoveryOf } : {}),
      ...(seed.injectionWarnings !== undefined ? { injectionWarnings: seed.injectionWarnings } : {}),
      ...(seed.grant ? { grant: seed.grant } : {}),
    },
    dispatch: {
      source: seed.source,
      scheduledAt: seed.slot?.scheduledAt ?? null,
      dispatchedAt: seed.dispatchedAt,
      latenessSeconds: seed.slot?.latenessSeconds ?? null,
      latenessClass: seed.slot?.latenessClass ?? null,
      skippedSlots: seed.slot?.skippedSlots ?? null,
      heldSlot: seed.slot?.heldSlot ?? null,
    },
    budget: {
      declared: seed.declared,
      measured: {
        iterations: extra.iterations,
        elapsedMinutes: extra.elapsedMs === null ? null : Math.round((extra.elapsedMs / MINUTE_MS) * 1000) / 1000,
        // No admitted kind reports its spend to this runner yet, so the cost is unknown, never zero.
        costUsd: null,
        costSource: null,
      },
    },
    posture: seed.posture,
    exit,
    evidence: seed.evidence,
    delivery: resolveDeliveryEntries(seed.delivery ?? null, exit, seed.replyTarget ?? null, seed.failureStreak ?? null, seed.noUpdate === true, seed.requestId !== null && seed.requestId !== undefined),
    actor: seed.actor ?? null,
    answeredBy: seed.answeredBy ?? null,
    until: extra.until ?? null,
    postRunCauses: extra.postRunCauses ?? [],
    // No workflow starts a run yet, so every record writes it as null.
    workflow: null,
    ...(seed.noUpdate === true ? { noUpdate: true } : {}),
    ...(seed.harnessSession !== undefined && seed.harnessSession !== null ? { harnessSession: seed.harnessSession } : {}),
  };
}

function observe(seed: RecordSeed, event: string, status: string, extra: Record<string, unknown> = {}): void {
  const stream = seed.evidence.observabilityStream;
  if (stream === null) return;
  try {
    observability.appendObservabilityEvent(
      stream,
      { event, status, label: seed.botId, ...extra },
      { producer: WORKFLOW, stream: 'bot-run', subject: seed.runId },
    );
  } catch {
    // Liveness rows are evidence; losing one never changes the run's outcome.
  }
}

function writeTerminal(stateRoot: string, record: RunRecord): string | null {
  const written = writeRunRecord(stateRoot, record);
  writeGenerationStamp(stateRoot, record.identity.repository);
  return written.ok ? written.value : null;
}

function refusalRecord(
  stateRoot: string,
  seed: RecordSeed,
  cause: RefusalCause,
  detail: string | null,
  itemId: string | null,
  leaseNonce: string | null,
): RunOutcome {
  const { reason, class: failureClass } = REFUSAL_CAUSES[cause];
  observe(seed, 'refused', 'stopped', { reason: cause });
  const recordPath = writeTerminal(
    stateRoot,
    buildRecord(
      seed,
      { reason, class: failureClass, needsYouItemId: null, refusal: { cause, itemId, detail } },
      { leaseNonce, resultEventId: null, iterations: 0, elapsedMs: null },
    ),
  );
  return { kind: 'refused', cause, detail, runId: seed.runId, recordPath, itemId };
}

/**
 * Close the record of a run whose lease was reclaimed, but only once its
 * owner process is proved gone and only if it left no record of its own.
 * Owner proved gone means its pid is gone or now belongs to a process that
 * started at another time.
 * A killed run's worktree is never removed here: it may hold half-made work,
 * so it is kept and its reason recorded.
 *
 * @returns The closed run's id, or null when nothing was closed.
 */
function closeKilledRun(stateRoot: string, lease: string, reclaimedPid: number, reclaimedToken: string | undefined, env: NodeJS.ProcessEnv): string | null {
  const sidePath = `${lease}.run.json`;
  let side: LeaseSideFile;
  try {
    side = JSON.parse(readFileSync(sidePath, 'utf8')) as LeaseSideFile;
  } catch {
    return null;
  }
  if (side.ownerPid !== reclaimedPid || ownerAlive(side.ownerPid, reclaimedToken)) return null;
  if (existsSync(recordFile(stateRoot, side.seed.identity, side.seed.runId))) return null;
  const tree = side.seed.evidence.worktree;
  if (tree !== undefined && tree !== null && tree.disposition === 'active' && side.seed.evidence.worktreePath !== null) {
    const verdict = inspectWorktree(
      side.seed.checkoutRoot,
      { ...tree, path: side.seed.evidence.worktreePath, branch: side.seed.evidence.branch ?? '', baseCommit: tree.baseCommit ?? '' },
      env,
    );
    const detail = [tree.detail, verdict.detail].filter((part): part is string => part !== null && part !== '').join('; ');
    side.seed.evidence.worktree = { ...tree, disposition: 'kept', keptReason: verdict.keptReason ?? 'killed', detail: detail === '' ? null : detail };
  }
  writeTerminal(
    stateRoot,
    buildRecord(
      side.seed,
      { reason: 'unknown', class: 'environment', needsYouItemId: null, refusal: null },
      { leaseNonce: side.acquireNonce, resultEventId: null, iterations: null, elapsedMs: null },
    ),
  );
  rmSync(sidePath, { force: true });
  return side.seed.runId;
}

/** The record's view of a tree in use by its run. */
function activeTreeEvidence(tree: BotWorktree, postureSource: WorktreeEvidence['postureSource']): WorktreeEvidence {
  return {
    postureSource,
    baseCommit: tree.baseCommit,
    links: tree.links,
    createdDirs: tree.createdDirs,
    setupMs: tree.setupMs,
    disposition: 'active',
    keptReason: null,
    detail: [
      `base from ${tree.baseSource ?? 'unknown'}`,
      ...(tree.skipped.length > 0 ? [`not linked: ${tree.skipped.map((entry) => `${entry.path} (${entry.why})`).join(', ')}`] : []),
    ].join('; '),
  };
}

/**
 * Send a terminal record's queued notices. A delivery failure is the
 * delivery's own outcome, recorded on its entry, and never the run's.
 */
function deliverTerminal(input: RunBotInput, stateRoot: string, identity: string, runId: string | null): void {
  if (runId === null || !existsSync(recordFile(stateRoot, identity, runId))) return;
  try {
    deliverRecord({
      stateRoot,
      identity,
      runId,
      env: input.env ?? process.env,
      checkoutRoot: input.checkoutRoot,
      ...(input.senders !== undefined ? { senders: input.senders } : {}),
    });
  } catch {
    // An entry left claimed by a throw reads as an uncertain send; it is never retried.
  }
}

// ───────────────────────────────────────────────────────────────────
// 4. PRECHECK
// ───────────────────────────────────────────────────────────────────

type PrecheckSkip = { cause: 'precheck-failed' | 'precheck-silent'; detail: string };

/** Signal a whole process group; one already gone is not an error. */
function signalGroup(pid: number, signal: NodeJS.Signals): void {
  try {
    process.kill(-pid, signal);
  } catch {
    // ESRCH: every member has exited.
  }
}

/**
 * Run the precheck in a process group of its own. A timeout signals only the
 * direct child when the group is shared, so anything the shell left in the
 * background would outlive the check and keep working in the checkout while
 * the run goes on. On timeout the whole group gets SIGTERM, then SIGKILL after
 * a short grace, and the check ends only once its output closes.
 */
function runPrecheck(command: string, cwd: string, env: NodeJS.ProcessEnv, timeoutMs: number): Promise<PrecheckSkip | null> {
  return new Promise((settle) => {
    const child = spawn('/bin/sh', ['-c', command], { cwd, env: commonEnv(env), stdio: ['ignore', 'pipe', 'pipe'], detached: true });
    let stdout = '';
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', (chunk: string) => {
      stdout += chunk;
    });
    child.stderr.resume();
    let timedOut = false;
    let killTimer: NodeJS.Timeout | undefined;
    const timer = setTimeout(() => {
      timedOut = true;
      if (child.pid === undefined) return;
      const pid = child.pid;
      signalGroup(pid, 'SIGTERM');
      killTimer = setTimeout(() => signalGroup(pid, 'SIGKILL'), PRECHECK_KILL_GRACE_MS);
    }, timeoutMs);
    let settled = false;
    const finish = (result: PrecheckSkip | null): void => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      clearTimeout(killTimer);
      settle(result);
    };
    child.on('error', (error: Error) => finish({ cause: 'precheck-failed', detail: error.message }));
    child.on('close', (code: number | null, signal: NodeJS.Signals | null) => {
      if (timedOut) {
        finish({ cause: 'precheck-failed', detail: `timed out after ${timeoutMs} ms; its process group was ended` });
      } else if (code !== 0) {
        finish({ cause: 'precheck-failed', detail: code === null ? `killed by ${String(signal)}` : `exit ${code}` });
      } else if (stdout.includes(PRECHECK_SILENT_MARKER)) {
        finish({ cause: 'precheck-silent', detail: `printed ${PRECHECK_SILENT_MARKER}` });
      } else {
        finish(null);
      }
    });
  });
}

// ───────────────────────────────────────────────────────────────────
// 5. POST-RUN SCAN
// ───────────────────────────────────────────────────────────────────

/** The prefix a vault row's key carries, so a scan names the secret rather than the row. */
const VAULT_KEY_PREFIX = 'vault:';

/** One text a scan looks for, with the name a redaction reports it under. */
interface ScanForm {
  name: string;
  value: string;
}

/**
 * Every text the scan looks for, built from the known-secret map.
 *
 * A vault row also contributes four encodings a child is likely to print instead
 * of the value itself: the lowercase hex, the unpadded base64, the URL-encoded
 * form and the JSON-string-escaped form a JSON event stream prints. The hex form
 * is the one the keychain stores, so a bot that reads its own keychain item back
 * prints it.
 *
 * @param known - The values every text is checked against.
 * @returns The forms to scan for, each long enough to be a secret.
 */
function scanForms(known: KnownSecrets): ScanForm[] {
  const forms: ScanForm[] = [];
  const seen = new Set<string>();
  const push = (name: string, value: string): void => {
    if (value.length < MIN_SECRET_LENGTH || seen.has(value)) return;
    seen.add(value);
    forms.push({ name, value });
  };
  for (const [key, value] of known) {
    if (value.length < MIN_SECRET_LENGTH) continue;
    const vault = key.startsWith(VAULT_KEY_PREFIX);
    const name = vault ? key.slice(VAULT_KEY_PREFIX.length) : key;
    push(name, value);
    if (!vault) continue;
    const bytes = Buffer.from(value, 'utf8');
    push(name, bytes.toString('hex'));
    // The unpadded text is the start of the padded one, so one form matches both.
    push(name, bytes.toString('base64').replace(/=+$/, ''));
    push(name, encodeURIComponent(value));
    // The escaped form is how a JSON log stream carries a value that holds a quote or a backslash.
    push(name, JSON.stringify(value).slice(1, -1));
  }
  return forms;
}

/**
 * Replace every stretch a known value covers with the name it is filed under.
 *
 * @param text - The text to redact.
 * @param forms - The values to look for.
 * @param matcher - The one-pass matcher over those values.
 * @returns The redacted text, the names used and how many stretches were replaced.
 */
function redactText(text: string, forms: ScanForm[], matcher: ReturnType<typeof createSecretMatcher>): { text: string; names: string[]; stretches: number } {
  const ranges = matcher.ranges(text);
  if (ranges.length === 0) return { text, names: [], stretches: 0 };
  const names: string[] = [];
  let out = '';
  let at = 0;
  for (const [start, end] of ranges) {
    // The longest value starting where the stretch starts names it, so a value that
    // begins the stretch wins over one buried inside it.
    let longest: ScanForm | null = null;
    for (const form of forms) {
      if (!text.startsWith(form.value, start)) continue;
      if (longest === null || form.value.length > longest.value.length) longest = form;
    }
    const inside = text.slice(start, end);
    const name = longest?.name ?? forms.filter((form) => inside.includes(form.value)).map((form) => form.name).sort()[0] ?? 'secret';
    names.push(name);
    out += `${text.slice(at, start)}[redacted: ${name}]`;
    at = end;
  }
  return { text: out + text.slice(at), names, stretches: ranges.length };
}

/**
 * Redact one file in place, through a temporary file renamed over it, so a reader
 * never sees a half-written copy.
 *
 * @param path - The file to redact.
 * @param forms - The values to look for.
 * @param matcher - The one-pass matcher over those values.
 * @returns The names used, how many stretches were replaced and whether the file was rewritten.
 */
function redactFile(path: string, forms: ScanForm[], matcher: ReturnType<typeof createSecretMatcher>): { names: string[]; stretches: number; rewritten: boolean } {
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch {
    return { names: [], stretches: 0, rewritten: false };
  }
  const names: string[] = [];
  let stretches = 0;
  // No value holds a newline, so a line at a time keeps every stretch inside one line.
  const lines = text.split('\n').map((line) => {
    const redacted = redactText(line, forms, matcher);
    names.push(...redacted.names);
    stretches += redacted.stretches;
    return redacted.text;
  });
  if (stretches === 0) return { names, stretches, rewritten: false };
  const temp = `${path}.${process.pid}.${randomBytes(6).toString('hex')}.tmp`;
  try {
    writeFileSync(temp, lines.join('\n'), { flag: 'wx', mode: statSync(path).mode & 0o777 });
    renameSync(temp, path);
    return { names, stretches, rewritten: true };
  } catch {
    rmSync(temp, { force: true });
    return { names, stretches, rewritten: false };
  }
}

/**
 * Redact every text a run produced: the child's two streams and every file in the
 * run folder and the receipt folder.
 *
 * @param known - The values every text is checked against.
 * @param outcome - The dispatch outcome whose streams are redacted.
 * @param folders - The folders to walk, in the order their places are reported.
 * @param runFolder - The run folder the reported places are relative to.
 * @returns The redacted streams and the cause to record, or null when nothing matched.
 */
function scanRunOutput(known: KnownSecrets, outcome: DispatchOutcome, folders: string[], runFolder: string): { stdout: string; stderr: string; cause: PostRunCause | null } {
  const forms = scanForms(known);
  if (forms.length === 0) return { stdout: outcome.stdout, stderr: outcome.stderr, cause: null };
  const matcher = createSecretMatcher(forms.map((form) => form.value));
  const names: string[] = [];
  const places: string[] = [];
  let stretches = 0;
  const stdout = redactText(outcome.stdout, forms, matcher);
  names.push(...stdout.names);
  stretches += stdout.stretches;
  if (stdout.stretches > 0) places.push('stdout');
  const stderr = redactText(outcome.stderr, forms, matcher);
  names.push(...stderr.names);
  stretches += stderr.stretches;
  if (stderr.stretches > 0) places.push('stderr');
  for (const folder of folders) {
    // A folder that does not exist is skipped, so a run that wrote no receipt costs nothing.
    const pending = [folder];
    for (let head = 0; head < pending.length; head += 1) {
      const current = pending[head] as string;
      let entries: string[];
      try {
        entries = readdirSync(current);
      } catch {
        continue;
      }
      for (const entry of entries) {
        const path = join(current, entry);
        const stats = lstatSync(path, { throwIfNoEntry: false });
        if (stats === undefined) continue;
        // A link is skipped rather than followed, so a scan never rewrites a file outside the run.
        if (stats.isSymbolicLink()) continue;
        if (stats.isDirectory()) {
          pending.push(path);
          continue;
        }
        if (!stats.isFile()) continue;
        const redacted = redactFile(path, forms, matcher);
        if (redacted.stretches === 0) continue;
        names.push(...redacted.names);
        stretches += redacted.stretches;
        places.push(`${relative(runFolder, path)}${redacted.rewritten ? '' : ' (not rewritten)'}`);
      }
    }
  }
  if (stretches === 0) return { stdout: stdout.text, stderr: stderr.text, cause: null };
  return {
    stdout: stdout.text,
    stderr: stderr.text,
    cause: { cause: 'secret-in-output', names: [...new Set(names)].sort(), detail: `${stretches} stretches in ${places.join(', ')}` },
  };
}

/**
 * Redact the final answer after it was decoded from the child's log stream.
 *
 * A JSON event stream carries a value in an escaped form the scan forms may not
 * predict, so the decoded text is checked again with the same forms before
 * anything reads it.
 *
 * @param known - The values every text is checked against.
 * @param answer - The decoded answer text.
 * @returns The redacted answer, the names used and how many stretches were replaced.
 */
function scanAnswer(known: KnownSecrets, answer: string): { text: string; names: string[]; stretches: number } {
  const forms = scanForms(known);
  if (forms.length === 0) return { text: answer, names: [], stretches: 0 };
  return redactText(answer, forms, createSecretMatcher(forms.map((form) => form.value)));
}

/**
 * The final answer of a recorded run, read back from its run folder for a reader such as
 * `bots runs show`. The stdout log is the copy the post-run scan already redacted, and the
 * decoded answer is checked again against every stored value, as the run itself checked it,
 * because decoding a JSON stream can turn an escaped value back into the stored one.
 *
 * @returns The answer text, or null when the run left no output or the secret store does not read.
 */
export function readRunAnswer(stateRoot: string, record: RunRecord, env: NodeJS.ProcessEnv): string | null {
  if (record.exit.reason !== (STOP.converged as string) && record.exit.reason !== AWAITING_DECISION) return null;
  let output: string;
  try {
    output = readFileSync(join(record.evidence.runFolder, 'stdout.log'), 'utf8');
  } catch {
    return null;
  }
  const kind = record.posture.executorKind as ExecutorKind;
  let decoded: string | null;
  try {
    decoded = finalAnswerText(kind, output);
  } catch {
    decoded = output;
  }
  if (decoded === null) return null;
  const known = collectAllKnownSecrets(env, record.identity.repositoryPath, stateRoot, record.identity.repository);
  if (!known.ok) return null;
  return scanAnswer(known.value, decoded).text;
}

// ───────────────────────────────────────────────────────────────────
// 6. RUN
// ───────────────────────────────────────────────────────────────────

function declaredPosture(definition: BotDefinition | null, config: RepoConfig): HonoredPosture {
  return {
    isolation: (definition?.posture.isolation ?? config.defaultIsolation) as HonoredPosture['isolation'],
    sandbox: definition?.posture.sandbox ?? null,
    executorKind: definition?.runtime.kind ?? 'unknown',
    model: typeof definition?.runtime.model === 'string' ? definition.runtime.model : null,
    apps: [],
    secretsUsed: [],
  };
}

/** The kept reason of a tree its run left for the run that resumes it. */
const AWAITING_DECISION_KEPT_REASON = AWAITING_DECISION;

/** What a resume learns from the record of the run it continues. */
interface ParkedTree {
  tree: BotWorktree;
  postureSource: WorktreeEvidence['postureSource'];
}

/**
 * Decide which tree a resumed run works in, from the parked run's own
 * record and never from the definition alone: the parked work is wherever
 * that run left it. A worktree bot whose parked run kept no tree, or a
 * shared bot whose parked run kept one, is refused, because either way the
 * resume would work somewhere the parked work is not.
 *
 * @returns The parked tree, null for a resume that works in the checkout, or a refusal.
 */
function parkedTreeFor(
  context: BotContext,
  item: NeedsYouItem,
  wantsTree: boolean,
): { ok: true; value: ParkedTree | null } | { ok: false; cause: RefusalCause; detail: string } {
  const parked = readRunRecord(context.stateRoot, context.identity, item.runId);
  if (!parked.ok) {
    // Without the parked record nothing says where the parked work is, so only a shared resume may go on.
    if (!wantsTree) return { ok: true, value: null };
    return { ok: false, cause: 'parked-worktree-missing', detail: `the parked run's record does not read (${parked.reason})` };
  }
  const { evidence } = parked.value.record;
  const kept = evidence.worktree ?? null;
  if (kept === null) {
    if (!wantsTree) return { ok: true, value: null };
    return { ok: false, cause: 'resume-posture-changed', detail: 'the parked run used no worktree; the definition now declares one' };
  }
  if (!wantsTree) {
    return { ok: false, cause: 'resume-posture-changed', detail: `the parked run worked in ${evidence.worktreePath ?? 'a worktree'}; the definition no longer declares one` };
  }
  if (kept.disposition !== 'kept' || kept.keptReason !== AWAITING_DECISION_KEPT_REASON || evidence.worktreePath === null || evidence.branch === null) {
    return { ok: false, cause: 'parked-worktree-missing', detail: `the parked run's tree was ${kept.disposition}${kept.keptReason !== null ? ` (${kept.keptReason})` : ''}, not kept for its answer` };
  }
  return {
    ok: true,
    value: {
      postureSource: kept.postureSource,
      tree: {
        path: evidence.worktreePath,
        branch: evidence.branch,
        baseSource: null,
        baseCommit: kept.baseCommit ?? '',
        links: kept.links,
        createdDirs: kept.createdDirs,
        skipped: [],
        setupMs: 0,
      },
    },
  };
}

/**
 * Settle a tree a refusal leaves before any child ran. A resumed tree goes back to waiting with
 * its item, and a fresh one is finished by the normal rules, so no refusal records a tree as active.
 */
function settleUnusedTree(
  seed: RecordSeed,
  tree: BotWorktree | null,
  resumed: boolean,
  checkoutRoot: string,
  env: NodeJS.ProcessEnv,
): void {
  if (tree === null || !seed.evidence.worktree) return;
  if (resumed) {
    seed.evidence.worktree = { ...seed.evidence.worktree, disposition: 'kept', keptReason: AWAITING_DECISION_KEPT_REASON };
  } else {
    const finished = finishBotWorktree(checkoutRoot, tree, env);
    const detail = [seed.evidence.worktree.detail, finished.detail].filter((part): part is string => part !== null && part !== '').join('; ');
    seed.evidence.worktree = { ...seed.evidence.worktree, disposition: finished.disposition, keptReason: finished.keptReason, detail: detail === '' ? null : detail };
  }
  observe(seed, 'worktree', seed.evidence.worktree.disposition, { reason: seed.evidence.worktree.keptReason });
}

/**
 * Restore a reopened tree's UTCP config when it differs from the checkout's, which is what a
 * run killed before its restore leaves behind. The tree's own git index says what the file
 * should hold, so no marker file is needed. A file the index does not track was left by a run,
 * so it is removed.
 */
function restoreOrphanedUtcpConfig(checkoutRoot: string, treePath: string, env: NodeJS.ProcessEnv): Result<null> {
  const read = (path: string): string | null => (existsSync(path) ? readFileSync(path, 'utf8') : null);
  const treeFile = join(treePath, UTCP_CONFIG_NAME);
  const entry = lstatSync(treeFile, { throwIfNoEntry: false });
  if (entry !== undefined && !entry.isFile()) rmSync(treeFile, { recursive: true, force: true });
  if (read(treeFile) === read(join(checkoutRoot, UTCP_CONFIG_NAME))) return { ok: true, value: null };
  const gitEnv: NodeJS.ProcessEnv = { ...env };
  for (const key of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_INDEX_FILE', 'GIT_COMMON_DIR']) delete gitEnv[key];
  const git = (args: string[]) => spawnSync('git', ['-C', treePath, ...args], { encoding: 'utf8', env: gitEnv, timeout: 30_000 });
  const tracked = git(['ls-files', '--error-unmatch', '--', UTCP_CONFIG_NAME]);
  if (tracked.status === 1) {
    rmSync(treeFile, { force: true });
    return { ok: true, value: null };
  }
  const restored = tracked.status === 0 ? git(['checkout', '--', UTCP_CONFIG_NAME]) : tracked;
  if (restored.status !== 0) {
    return { ok: false, reason: 'utcp-config-unrestored', detail: (restored.stderr ?? '').trim() || 'git did not restore the file' };
  }
  return { ok: true, value: null };
}

/** The line every prompt this runtime composes names its spec folder on, which gives a parked prompt a fixed place for the working-place line. */
const SPEC_FOLDER_LINE_START = 'Bound spec folder: ';

/**
 * Give a parked prompt the current working-place line. A prompt parked before
 * the line existed gains it after its spec-folder line. A parked line naming
 * the same directory is replaced, because a resume always has a new run folder
 * and a shared checkout's branch may have moved. A line naming another
 * directory is refused, because the child would be told to work where it does
 * not start. The line is placed by position and never by replacing body text.
 */
function placeWorkingLine(prompt: string, place: WorkingPlace): Result<string> {
  const current = workingPlaceLine(place);
  const lines = prompt.split('\n');
  const at = lines.findIndex((line) => line.startsWith(WORKING_PLACE_PREFIX));
  if (at === -1) {
    const specAt = lines.findIndex((line) => line.startsWith(SPEC_FOLDER_LINE_START));
    lines.splice(specAt === -1 ? 1 : specAt + 1, 0, current);
    return { ok: true, value: lines.join('\n') };
  }
  const parked = lines[at] as string;
  const cut = parked.indexOf(WORKING_PLACE_FOLDER_MARKER);
  const parkedPlace = cut === -1 ? parked : parked.slice(0, cut);
  const placeHead = `${WORKING_PLACE_PREFIX}${place.path}`;
  if (parkedPlace !== placeHead && !parkedPlace.startsWith(`${placeHead}${WORKING_PLACE_BRANCH_CLAUSE}`)) {
    return { ok: false, reason: 'the parked prompt names another working place' };
  }
  lines[at] = current;
  return { ok: true, value: lines.join('\n') };
}

/**
 * The harness session of an interrupted run a recovery reopens. A record that names its session
 * gives it when the kind and folder match. A run killed before its record was written has none,
 * and its session id is the one derived from its run id, the same id it was started under.
 */
function recoveredHarnessSession(context: BotContext, interruptedRunId: string, kind: string, workDir: string): { kind: string; id: string; folder: string } | null {
  if (!isSafeSegment(interruptedRunId)) return null;
  const read = readRunRecord(context.stateRoot, context.identity, interruptedRunId);
  if (!read.ok) return { kind, id: sessionIdFor(interruptedRunId), folder: workDir };
  const session = read.value.record.harnessSession;
  if (session === undefined) return null;
  return { kind: session.kind, id: session.id, folder: read.value.record.evidence.worktreePath ?? read.value.record.identity.repositoryPath };
}

/**
 * The continuation series a run belongs to: the key of the queued continuation it was, or, for
 * the resume of a parked run, the series that parked run belonged to, or a series rooted at the
 * parked run when it was the first of one. A resume therefore never starts a fresh count.
 */
function continuationSeries(context: BotContext, request: RunRequest, resumeItem: NeedsYouItem | null): { root: string; count: number } | null {
  if (request.kind === 'queued') return request.source === CONTINUE_SOURCE ? parseContinueKey(request.eventKey) : null;
  if (request.kind !== 'resume' || resumeItem === null) return null;
  const parked = readRunRecord(context.stateRoot, context.identity, resumeItem.runId);
  if (!parked.ok) return null;
  return parseContinueKey(parked.value.record.request.eventKey) ?? { root: resumeItem.runId, count: 0 };
}

/** The harness session a parked run's child ran in and the folder it worked in, or null when its record names none. */
function parkedHarnessSession(context: BotContext, parkedRunId: string): { kind: string; id: string; folder: string } | null {
  const parked = readRunRecord(context.stateRoot, context.identity, parkedRunId);
  if (!parked.ok) return null;
  const session = parked.value.record.harnessSession;
  if (session === undefined) return null;
  return { kind: session.kind, id: session.id, folder: parked.value.record.evidence.worktreePath ?? parked.value.record.identity.repositoryPath };
}

function loadResumeItem(context: BotContext, botId: string, itemId: string): Result<NeedsYouItem> {
  if (!isSafeSegment(itemId)) return { ok: false, reason: 'item-id-invalid' };
  const item = readNeedsYouItem(context.stateRoot, context.identity, itemId);
  if (!item.ok) return item;
  if (item.value.botId !== botId) return { ok: false, reason: 'item-bot-mismatch' };
  const state = needsYouState(item.value);
  if (state !== 'answered') return { ok: false, reason: `item-${state}` };
  return item;
}

/** Whether the operator installed this bot with full access. The record is read directly because the installer imports the drain, which imports this module. A bot with no install record, or one that does not read, has none. */
function installGrantsFullAccess(stateRoot: string, identity: string, botId: string): boolean {
  try {
    const parsed: unknown = JSON.parse(readFileSync(installFile(stateRoot, identity, botId), 'utf8'));
    return typeof parsed === 'object' && parsed !== null && (parsed as { fullAccess?: unknown }).fullAccess === true;
  } catch {
    return false;
  }
}

/** The class of an error thrown inside a run: a system call failure is the environment's, anything else the runner's own. */
function thrownClass(error: unknown): FailureClass {
  const code = (error as NodeJS.ErrnoException | null)?.code;
  return typeof code === 'string' && /^E[A-Z]+$/.test(code) ? 'environment' : 'hub';
}

/**
 * Close a run that threw. A record already written for the run stands, so a
 * run keeps exactly one record whatever point the throw came from.
 */
function closeThrownRun(stateRoot: string, seed: RecordSeed, leaseNonce: string | null, error: unknown): RunOutcome {
  const failureClass = thrownClass(error);
  const path = recordFile(stateRoot, seed.identity, seed.runId);
  if (existsSync(path)) {
    return { kind: 'failed', reason: 'runner-error', class: failureClass, runId: seed.runId, recordPath: path, recursionGuard: false };
  }
  observe(seed, 'terminal', 'stopped', { reason: 'runner-error' });
  const recordPath = writeTerminal(
    stateRoot,
    buildRecord(
      seed,
      { reason: 'runner-error', class: failureClass, needsYouItemId: null, refusal: null },
      { leaseNonce, resultEventId: null, iterations: null, elapsedMs: null },
    ),
  );
  return { kind: 'failed', reason: 'runner-error', class: failureClass, runId: seed.runId, recordPath, recursionGuard: false };
}

/**
 * Run one bot once.
 *
 * @returns The outcome: a refusal before dispatch, a run failure, a
 *   completed run or a run parked as `awaiting-decision`.
 */
export async function runBot(input: RunBotInput): Promise<RunOutcome> {
  const env = input.env ?? process.env;
  const request: RunRequest = input.request ?? { kind: 'manual' };
  const minuteMs = input.minuteMs ?? MINUTE_MS;

  const resolved = resolveBotContext({ checkoutRoot: input.checkoutRoot, skilledTree: input.skilledTree, env: input.resolveEnv ?? env });
  // A job honours its installed pin rather than comparing it, so context resolution never reports a
  // mismatch here: that refusal belongs to the shell guard the CLI runs before it calls the runner.
  if (!resolved.ok) {
    return { kind: 'refused', cause: 'identity-unknown', detail: resolved.reason, runId: null, recordPath: null, itemId: null };
  }
  const context = resolved.value;
  if (!isSafeSegment(input.botId)) {
    return { kind: 'refused', cause: 'definition-missing', detail: 'bot-id-invalid', runId: null, recordPath: null, itemId: null };
  }

  // An unknown id has no definition digest to key a record by, so it writes none.
  const path = definitionPath(context.checkoutRoot, input.botId);
  let bytes: Buffer;
  try {
    bytes = readFileSync(path);
  } catch {
    return { kind: 'refused', cause: 'definition-missing', detail: path, runId: null, recordPath: null, itemId: null };
  }
  const definitionDigest = digestOf(bytes);
  // Parsed from the bytes just hashed, so the approval check and the run see one definition.
  const parsed = parseDefinition(bytes.toString('utf8'));
  const definition = parsed.ok ? parsed.value : null;

  const runId = newRunId();
  const runFolder = resolveRunFolder({ skilledTree: context.skilledTree, identity: context.identity, runId });
  if (!runFolder.ok) {
    return { kind: 'refused', cause: 'run-folder-refused', detail: runFolder.reason, runId: null, recordPath: null, itemId: null };
  }
  ensureIdentityState(context.stateRoot, context.identity);
  const evidence = evidenceFor(runFolder.value, receiptFolder(context.stateRoot, context.identity, runId));

  // A scheduled fire carries the job's marker, and a queued or resume run is only started by the drain, so both run under a job's environment where the pinned operator is the actor. A run a person types is the OS user or --as.
  const scheduled = env[SCHEDULED_FIRE_ENV] === '1' || request.kind === 'scheduled' || request.kind === 'queued' || request.kind === 'resume';
  const resolvedActor = resolveActor({ as: input.actor ?? null, env, scheduled });

  const seed: RecordSeed = {
    identity: context.identity,
    checkoutRoot: context.checkoutRoot,
    botId: input.botId,
    runId,
    definitionDigest,
    requestId: request.kind === 'queued' || request.kind === 'resume' ? request.requestId : null,
    resumedItemId: request.kind === 'resume' ? request.itemId : null,
    firedSlot: request.kind === 'queued' ? request.firedSlot : null,
    eventKey: request.kind === 'queued' ? request.eventKey ?? null : null,
    ...(request.kind === 'queued' && request.recoveryOf !== undefined ? { recoveryOf: request.recoveryOf } : {}),
    ...(request.kind === 'queued' && request.injectionWarnings !== undefined ? { injectionWarnings: request.injectionWarnings } : {}),
    source: request.kind === 'queued' ? request.source : request.kind === 'scheduled' ? SCHEDULE_SOURCE : request.kind,
    dispatchedAt: new Date().toISOString(),
    declared: definition?.budget ?? { maxIterations: 0, maxDurationMinutes: 0, timeoutSeconds: 0 },
    posture: declaredPosture(definition, context.config),
    evidence,
    delivery: definition?.delivery ?? null,
    replyTarget: request.kind === 'queued' || request.kind === 'resume' ? request.delivery ?? null : null,
    actor: resolvedActor.ok ? resolvedActor.value : null,
    answeredBy: null,
  };

  // From here on a run has a seed, so a throw anywhere still ends in one record.
  let outcome: RunOutcome;
  try {
    mkdirSync(evidence.ledgerDir as string, { recursive: true, mode: STATE_DIR_MODE });
    // The audited runner reads its state log before appending a failure row, so it must exist.
    appendFileSync(join(evidence.ledgerDir as string, 'state.jsonl'), '');
    observe(seed, 'started', 'running', { mode: request.kind });
    outcome = await runSeeded(input, context, request, minuteMs, seed, definition, parsed);
  } catch (error: unknown) {
    outcome = closeThrownRun(context.stateRoot, seed, null, error);
  }
  // The routine state names the newest run, so a routines view shows it without reading every record.
  if (outcome.runId !== null) {
    try {
      const terminal = readRunRecord(context.stateRoot, context.identity, outcome.runId);
      if (terminal.ok) recordLastRun(context.stateRoot, context.identity, input.botId, terminal.value.record);
    } catch {
      // The last-run line is a view aid, so losing it never changes the run's outcome.
    }
  }
  // The terminal record is on disk before the first send starts.
  deliverTerminal(input, context.stateRoot, context.identity, outcome.runId);
  return outcome;
}

/**
 * The part of a run that follows its seed: the checks before the lease, the
 * lease, and everything the lease guards. The caller closes a throw from here
 * with one record; a throw once the lease is held is closed here, with the
 * lease nonce, before the lease is released.
 */
async function runSeeded(
  input: RunBotInput,
  context: BotContext,
  request: RunRequest,
  minuteMs: number,
  seed: RecordSeed,
  definition: BotDefinition | null,
  parsed: ReturnType<typeof parseDefinition>,
): Promise<RunOutcome> {
  const env = input.env ?? process.env;
  const runId = seed.runId;
  const evidence = seed.evidence;
  const runFolderPath = evidence.runFolder;

  // An unattended run trusts nothing a drifted file says, its trigger included, so this comes first.
  const approval = { stateRoot: context.stateRoot, identity: context.identity, checkoutRoot: context.checkoutRoot, botId: input.botId, definitionDigest: seed.definitionDigest };
  if (request.kind !== 'manual') {
    const unapproved = checkApproval(approval);
    if (unapproved !== null) return refusalRecord(context.stateRoot, seed, unapproved.cause, unapproved.detail, null, null);
  }

  if (definition === null || definition.id !== input.botId) {
    const detail = parsed.ok ? 'id-mismatch' : parsed.reason;
    return refusalRecord(context.stateRoot, seed, 'definition-malformed', detail, null, null);
  }

  if (request.kind === 'manual') {
    try {
      approveDefinition({ ...approval, by: 'manual-run' });
    } catch (error: unknown) {
      // The manual run itself needs no approval; an unattended run left unapproved refuses visibly.
      observe(seed, 'approval-unwritten', 'running', { detail: error instanceof Error ? error.message : String(error) });
    }
  }

  // A fire is accounted before any later check can refuse it, so a held,
  // disabled or paused fire still counts its slot once and never again.
  if (request.kind === 'scheduled') {
    const fired = recordScheduledFire({
      stateRoot: context.stateRoot,
      identity: context.identity,
      botId: input.botId,
      scheduleIndex: request.scheduleIndex,
      trigger: definition.trigger,
      // Every cron start of the bot shares one job, so the fire is read against the slots of all of them.
      expressions: cronExpressions(definition.routine, definition.trigger),
      firedAt: request.firedAt ?? new Date(),
      runId,
      summaryCap: context.config.retention.skippedSlotsPerSummary,
    });
    if (!fired.ok) {
      return refusalRecord(context.stateRoot, seed, 'schedule-stale', `${fired.reason}${fired.detail !== undefined ? `: ${fired.detail}` : ''}`, null, null);
    }
    const { scheduledAt, latenessSeconds, latenessClass, skippedSlots } = fired.value;
    seed.slot = { scheduledAt, latenessSeconds, latenessClass, skippedSlots, heldSlot: null };
    seed.firedSlot = scheduledAt;
  }

  // A bot the fatigue threshold switched off reads as fatigued rather than disabled, decided here because
  // this check refuses before anything else could name it. Disabled is read first, so a bot that is
  // both fatigued and completed reports the state the operator has to act on.
  if (readSwitch(context.stateRoot, context.identity, input.botId, 'disabled') !== null) {
    const cause = disabledCause(readRoutineState(context.stateRoot, context.identity, input.botId).state);
    return refusalRecord(context.stateRoot, seed, cause, null, null, null);
  }
  if (readSwitch(context.stateRoot, context.identity, input.botId, 'completed') !== null) {
    return refusalRecord(context.stateRoot, seed, 'routine-completed', null, null, null);
  }

  let resumeItem: NeedsYouItem | null = null;
  if (request.kind === 'resume') {
    const item = loadResumeItem(context, input.botId, request.itemId);
    if (!item.ok) return refusalRecord(context.stateRoot, seed, 'resume-item-invalid', item.reason, request.itemId, null);
    resumeItem = item.value;
    seed.answeredBy = resumeItem.answer?.by ?? null;
    // A grant can be read back from the run after its item is gone.
    const granted = resumeItem.grants ?? null;
    // A standing grant that answered the item is named too, so the run shows no person decided it.
    const grantId = resumeItem.answer?.grantId;
    seed.grant = granted !== null && granted.scope !== null && granted.grantedBy !== null
      ? { itemId: resumeItem.id, kind: granted.kind, scope: granted.scope, by: granted.grantedBy, ...(grantId !== undefined ? { grantId } : {}) }
      : null;
  }
  const hold = holdForBot(context.stateRoot, context.identity, input.botId);
  if (hold?.kind === 'open') {
    if (seed.slot) {
      // The fired slot is counted as skipped, once, and never backfilled once the item closes.
      seed.slot.heldSlot = { at: seed.slot.scheduledAt ?? seed.dispatchedAt, reason: HELD_SLOT_REASON };
    }
    return refusalRecord(
      context.stateRoot,
      seed,
      'awaiting-decision-hold',
      `answer it first: bots inbox lists item ${hold.item.id}`,
      hold.item.id,
      null,
    );
  }
  if (hold?.kind === 'unlistable') {
    return refusalRecord(
      context.stateRoot,
      seed,
      'needs-you-unlistable',
      `the needs-you folder could not be listed (${hold.code}); an open item of this bot may be in it`,
      null,
      null,
    );
  }
  if (hold?.kind === 'unreadable') {
    return refusalRecord(
      context.stateRoot,
      seed,
      'needs-you-unreadable',
      `needs-you item ${hold.itemIds.join(', ')} does not read and may be this bot's; repair or remove it`,
      hold.itemIds[0] ?? null,
      null,
    );
  }
  // A continuation goes on from the run it names. A newer run of the bot since then has already
  // gone on from there, so the continuation is refused rather than repeat that work. Run ids sort
  // by their start, and only a newer one counts: the run that queued this continuation records
  // itself after queueing it, so a drain may read an older last run here.
  const series = request.kind === 'queued' && request.source === CONTINUE_SOURCE ? parseContinueKey(request.eventKey) : null;
  if (series !== null) {
    const last = readRoutineState(context.stateRoot, context.identity, input.botId).state.lastRunId;
    if (last !== null && last > series.previous) {
      return refusalRecord(context.stateRoot, seed, 'continuation-superseded', `run ${last} is newer than run ${series.previous}`, null, null);
    }
  }
  // An answered question holds the bot's other unattended runs until its resume has run, so the
  // resume finds the lease free and no newer question in its way. A manual run is the operator's own.
  if (request.kind === 'scheduled' || request.kind === 'queued') {
    const waiting = itemAwaitingResume(context.stateRoot, context.identity, input.botId);
    if (waiting !== null) {
      if (seed.slot) seed.slot.heldSlot = { at: seed.slot.scheduledAt ?? seed.dispatchedAt, reason: HELD_SLOT_REASON };
      return refusalRecord(
        context.stateRoot,
        seed,
        'awaiting-resume-hold',
        `item ${waiting.id} is answered and its resume has not run yet; it runs from the queue`,
        waiting.id,
        null,
      );
    }
  }

  const specFolder = resumeItem?.specFolder ?? definition.specFolder;
  const budgetSeconds = (definition.budget.maxDurationMinutes * minuteMs) / 1000;
  const boundIsBudget = budgetSeconds < definition.budget.timeoutSeconds;
  const boundSeconds = boundIsBudget ? budgetSeconds : definition.budget.timeoutSeconds;

  const key = leaseKey(context.identity, input.botId, specFolder);
  const lease = leaseFile(context.stateRoot, context.identity, key);
  const nowIso = new Date().toISOString();
  // The heartbeat keeps the lease fresh while the child works, so the lease is
  // short and a run that dies without releasing it frees its bot within minutes
  // even when its pid is reused.
  const ttlMs = LEASE_HEARTBEAT_TTL_MS;
  // A run that died can leave its executor child working in a group of its own, with nobody to end
  // it. Its bot stays busy until that child is gone, or until the deadline its run would have
  // enforced, when the child is ended the way a timeout ends it.
  const leftover = await settleRunChild(`${lease}.run.json`);
  if (leftover.state === 'working' && leftover.child !== null) {
    return refusalRecord(context.stateRoot, seed, 'lease-held', `held by pid ${leftover.child.pid}, the child of a run that died`, null, null);
  }
  const acquired = acquireLoopLock(lease, {
    ownerPid: process.pid,
    ...(ownStartToken() !== null ? { ownerStartToken: ownStartToken() as string } : {}),
    startedAtIso: nowIso,
    ttlMs,
    lastHeartbeatIso: nowIso,
    packetId: key,
    runtimeKind: 'main',
    ownerKind: 'process',
    phase: 'running',
  });
  if (!acquired.acquired) {
    return refusalRecord(
      context.stateRoot,
      seed,
      'lease-held',
      acquired.holder === undefined ? null : `held by pid ${acquired.holder.ownerPid}`,
      null,
      null,
    );
  }
  const nonce = acquired.lock.acquireNonce ?? null;
  const sidePath = `${lease}.run.json`;

  // The lease is held from here, so every exit path below releases it.
  let heartbeat: ReturnType<typeof setInterval> | null = null;
  try {
    if (acquired.reclaimed !== undefined) {
      const closed = closeKilledRun(context.stateRoot, lease, acquired.reclaimed.ownerPid, acquired.reclaimed.ownerStartToken, env);
      deliverTerminal(input, context.stateRoot, context.identity, closed);
    }
    writeStateAtomic(sidePath, { ownerPid: process.pid, acquireNonce: nonce, seed } satisfies LeaseSideFile);
    // A timer per run rather than the loop lock's one shared heartbeat, because two runs
    // can now be in flight in one process and the shared heartbeat serves only the latest.
    // A refresh that returns false means the lease is no longer this run's, so another run
    // of the bot may start. The run is not stopped, because ending it mid-dispatch would lose
    // its work; it says so once on stderr and stops refreshing a lease it no longer holds.
    heartbeat = setInterval(() => {
      let refreshed: boolean;
      try {
        refreshed = refreshRunLease(lease, nonce);
      } catch {
        // A refresh that throws leaves the lease to its TTL, and the next tick tries again.
        return;
      }
      if (!refreshed) {
        process.stderr.write(`bots: ${input.botId} run ${seed.runId} lost its lease; another run of the bot may start beside it\n`);
        if (heartbeat !== null) clearInterval(heartbeat);
      }
    }, input.leaseHeartbeatMs ?? LEASE_HEARTBEAT_INTERVAL_MS);
    heartbeat.unref();

    if (readSwitch(context.stateRoot, context.identity, input.botId, 'paused') !== null) {
      return refusalRecord(context.stateRoot, seed, 'paused', null, null, nonce);
    }

    if (definition.precheck !== null) {
      const skipped = await runPrecheck(definition.precheck, context.checkoutRoot, env, input.precheckTimeoutMs ?? PRECHECK_TIMEOUT_MS);
      if (skipped !== null) return refusalRecord(context.stateRoot, seed, skipped.cause, skipped.detail, null, nonce);
    }

    const posture = validatePosture(definition, context.config, { fullAccess: installGrantsFullAccess(context.stateRoot, context.identity, input.botId) });
    if (!posture.ok) {
      return refusalRecord(context.stateRoot, seed, 'posture-refused', `${posture.reason}: ${posture.detail ?? ''}`.trim(), null, nonce);
    }
    seed.posture = posture.value.posture;

    // A filtered config narrows only a child that starts in its own tree, because the project
    // pin resolves against the child's working folder. A declaration anywhere else is refused
    // before any config is read, so the refusal names the isolation the author can change.
    const declaredApps = definition.posture.apps;
    if (declaredApps !== null && posture.value.posture.isolation !== 'worktree') {
      return refusalRecord(
        context.stateRoot,
        seed,
        'apps-unenforceable',
        `apps is declared and isolation is ${posture.value.posture.isolation}, so a filtered config needs a worktree`,
        null,
        nonce,
      );
    }
    const apps = resolveApps(context.checkoutRoot, declaredApps);
    if (!apps.ok) return refusalRecord(context.stateRoot, seed, 'apps-refused', `${apps.reason}: ${apps.detail ?? ''}`.trim(), null, nonce);
    // Every run writes its copy before any tree exists: it is the evidence the child's UTCP_CONFIG_FILE names.
    const utcp = writeRunUtcpConfig({ runFolder: runFolderPath, source: apps.value.source, honored: apps.value.honored });
    if (!utcp.ok) return refusalRecord(context.stateRoot, seed, 'apps-refused', `${utcp.reason}: ${utcp.detail ?? ''}`.trim(), null, nonce);
    seed.posture = { ...seed.posture, apps: apps.value.honored, secretsUsed: [] };

    // The secret is resolved after the precheck, so no precheck ever sees its value, which lives
    // only in this function and the dispatch input.
    const secretEnv: Record<string, string> = {};
    const secretName = definition.posture.secrets;
    if (secretName !== null) {
      const resolved = resolveSecret(context.stateRoot, context.identity, secretName, { env });
      if (!resolved.ok) return refusalRecord(context.stateRoot, seed, resolved.reason as RefusalCause, resolved.detail ?? null, null, nonce);
      secretEnv[secretEnvKey(secretName)] = resolved.value;
      seed.posture = { ...seed.posture, secretsUsed: [secretName] };
    }

    // Only the bot that asked for a cursor is handed one, and only a value a completed run stored.
    // A cursor file that does not read refuses the fire, so the file is never replaced.
    const cursorEnv: Record<string, string> = {};
    if (definition.cursor) {
      const stored = readBotCursor(context.stateRoot, context.identity, input.botId);
      if (!stored.ok) return refusalRecord(context.stateRoot, seed, 'cursor-unreadable', stored.detail ?? null, null, nonce);
      if (stored.value !== null) cursorEnv[CURSOR_ENV] = stored.value;
    }

    // A resumed run re-sends its parked prompt, which already holds the skill blocks its first
    // attempt loaded, so no body is read again and the record carries the parked run's skills.
    let loadedSkills: LoadedSkill[] = [];
    if (resumeItem === null && definition.skills.length > 0) {
      const pins = resolveSkillPins({ stateRoot: context.stateRoot, identity: context.identity, botId: input.botId, manual: request.kind === 'manual' });
      const loaded = loadSkills({ skilledTree: context.skilledTree, names: definition.skills, pins });
      if (!loaded.ok) return refusalRecord(context.stateRoot, seed, loaded.reason as RefusalCause, loaded.detail ?? null, null, nonce);
      loadedSkills = loaded.value;
      seed.posture = { ...seed.posture, skills: loadedSkills.map(({ name, digest }) => ({ name, digest })) };
    } else if (resumeItem !== null) {
      const parked = readRunRecord(context.stateRoot, context.identity, resumeItem.runId);
      const parkedSkills = parked.ok ? parked.value.record.posture.skills ?? [] : [];
      if (parkedSkills.length > 0) seed.posture = { ...seed.posture, skills: parkedSkills };
    }

    // Memory reaches only a freshly composed prompt: a resumed run re-sends its parked prompt as it was.
    const memory: Array<{ path: string; block: string }> = [];
    if (resumeItem === null && definition.memory) {
      const own = botMemoryFile(context.stateRoot, context.identity, input.botId);
      if (!own.ok) throw new Error(own.reason);
      for (const path of [sharedMemoryFile(context.stateRoot), own.value]) {
        const block = renderMemoryBlock(path, readMemoryFile(path).entries);
        if (block !== null) memory.push({ path, block });
      }
    }
    // The bot's AGENTS.md reaches only a freshly composed prompt, as memory does: a resumed run re-sends its parked prompt.
    let agents: AgentsFile | null = null;
    if (resumeItem === null) {
      const read = readAgentsFile(context.checkoutRoot, input.botId);
      if (!read.ok) return refusalRecord(context.stateRoot, seed, read.reason as RefusalCause, read.detail ?? null, null, nonce);
      agents = read.value;
    }
    // Every stored value guards every body, a bot that declares no secret included, because its body could still carry one.
    const allKnown = collectAllKnownSecrets(env, context.checkoutRoot, context.stateRoot, context.identity);
    if (!allKnown.ok) return refusalRecord(context.stateRoot, seed, 'secret-store-unreadable', allKnown.detail ?? null, null, nonce);
    const known = allKnown.value;
    const texts: Array<[string, string]> = [['body', definition.body]];
    if (agents !== null) texts.push(['AGENTS.md', agents.text]);
    for (const { path, block } of memory) texts.push([`memory ${path}`, block]);
    if (resumeItem !== null) {
      texts.push(['question', resumeItem.question], ['answer', resumeItem.answer?.text ?? '']);
    }
    const requestPrompt = request.kind === 'queued' && request.prompt.trim() !== '' ? request.prompt : null;
    if (requestPrompt !== null) texts.push(['request prompt', requestPrompt]);
    for (const [label, text] of texts) {
      const match = findSecretLiteral(text, known);
      if (match !== null) {
        return refusalRecord(context.stateRoot, seed, 'body-secret', `${label} holds a literal of ${match.kind} ${match.name}`, null, nonce);
      }
    }

    const kind = posture.value.executor.kind as ExecutorKind;
    let prompt: string | null = null;
    if (resumeItem !== null) {
      const resumed = buildResumedPrompt(resumeItem);
      if (!resumed.ok) return refusalRecord(context.stateRoot, seed, 'resume-item-invalid', resumed.reason, resumeItem.id, nonce);
      prompt = resumed.value;
    }

    const resultLedger = openResultLedger({
      ledgerDir: evidence.ledgerDir as string,
      authorityRoot: sharedStatePaths(context.stateRoot).authority,
      checkoutRoot: context.checkoutRoot,
    });
    if (!resultLedger.ok) {
      return refusalRecord(
        context.stateRoot,
        seed,
        'result-ledger-unbound',
        `${resultLedger.reason}${resultLedger.detail !== undefined ? `: ${resultLedger.detail}` : ''}`,
        null,
        nonce,
      );
    }

    // The tree is made after every refusal but the executor's own, which finishes it.
    let tree: BotWorktree | null = null;
    const wantsTree = posture.value.posture.isolation === 'worktree';
    const parkedTree = resumeItem !== null ? parkedTreeFor(context, resumeItem, wantsTree) : null;
    if (parkedTree !== null && !parkedTree.ok) {
      return refusalRecord(context.stateRoot, seed, parkedTree.cause, parkedTree.detail, resumeItem?.id ?? null, nonce);
    }
    if (parkedTree !== null && parkedTree.value !== null) {
      // A resume continues the parked work, so it works in the parked tree and never makes a fresh one.
      const parkedHandle = parkedTree.value.tree;
      const reopened = reopenBotWorktree(context.checkoutRoot, parkedHandle, env);
      if (!reopened.ok) {
        return refusalRecord(context.stateRoot, seed, 'parked-worktree-missing', reopened.detail ?? reopened.reason, resumeItem?.id ?? null, nonce);
      }
      // A run killed between writing the filtered copy and putting the tree's own file back
      // leaves the copy behind, so the tree's file is restored before this run writes anything.
      const restored = restoreOrphanedUtcpConfig(context.checkoutRoot, parkedHandle.path, env);
      if (!restored.ok) {
        return refusalRecord(context.stateRoot, seed, 'apps-refused', `${restored.reason}: ${restored.detail ?? ''}`.trim(), resumeItem?.id ?? null, nonce);
      }
      if (prompt !== null && runsOutsideCheckout(kind) && !prompt.includes(checkoutLine(parkedHandle.path))) {
        // A child that starts outside the checkout reads files only through the
        // path its prompt names. The parked prompt must name the tree this run
        // works in, built by the same line builder; one that names another folder,
        // or none, is refused rather than handed to a child with a stale path.
        // The check runs before the record takes the tree, so the tree stays kept.
        return refusalRecord(context.stateRoot, seed, 'resume-item-invalid', 'the parked prompt does not name the parked tree as its checkout', resumeItem?.id ?? null, nonce);
      }
      tree = parkedHandle;
      seed.evidence = {
        ...seed.evidence,
        worktreePath: tree.path,
        branch: tree.branch,
        worktree: { ...activeTreeEvidence(tree, parkedTree.value.postureSource), detail: `resumed the tree kept by run ${resumeItem?.runId ?? 'unknown'}` },
      };
      writeStateAtomic(sidePath, { ownerPid: process.pid, acquireNonce: nonce, seed } satisfies LeaseSideFile);
      observe(seed, 'worktree', 'running', { branch: tree.branch, resumed: true });
    } else if (wantsTree) {
      const postureSource = definition.posture.isolation !== null ? 'definition' : 'repository-default';
      const made = createBotWorktree({
        checkoutRoot: context.checkoutRoot,
        skilledTree: context.skilledTree,
        botId: input.botId,
        config: context.config,
        env,
        ...(input.namingScript !== undefined ? { namingScript: input.namingScript } : {}),
      });
      if (!made.ok) {
        const detail = `${made.reason}${made.detail !== undefined ? `: ${made.detail}` : ''}`;
        if (made.kept === null) return refusalRecord(context.stateRoot, seed, 'worktree-refused', detail, null, nonce);
        seed.evidence = {
          ...seed.evidence,
          worktreePath: made.kept.path,
          branch: made.kept.branch,
          worktree: { ...activeTreeEvidence(made.kept, postureSource), disposition: 'kept', keptReason: 'half-provisioned', detail },
        };
        return refusalRecord(context.stateRoot, seed, 'worktree-setup-failed', detail, null, nonce);
      }
      tree = made.value;
      seed.evidence = { ...seed.evidence, worktreePath: tree.path, branch: tree.branch, worktree: activeTreeEvidence(tree, postureSource) };
      // A run killed from here on is closed by whoever reclaims the lease, so the side file must name the tree.
      writeStateAtomic(sidePath, { ownerPid: process.pid, acquireNonce: nonce, seed } satisfies LeaseSideFile);
      observe(seed, 'worktree', 'running', { branch: tree.branch, setup_ms: tree.setupMs });
    }
    const workDir = tree?.path ?? context.checkoutRoot;

    // A tree keeps the branch it was made on, so only a shared run reads git. One value feeds the record and the prompt, so they cannot disagree.
    const branch = tree !== null ? tree.branch : checkoutBranch(context.checkoutRoot, env);
    seed.evidence = { ...seed.evidence, branch };
    const workingPlace: WorkingPlace = { path: workDir, branch, runFolder: runFolderPath };

    if (prompt !== null) {
      // Only a resumed run has a prompt here, and it is the parked one, so it is checked rather than recomposed.
      const placed = placeWorkingLine(prompt, workingPlace);
      if (!placed.ok) {
        // A resumed tree goes back to waiting with its item, so the refusal never records it as active.
        if (seed.evidence.worktree) seed.evidence.worktree = { ...seed.evidence.worktree, disposition: 'kept', keptReason: AWAITING_DECISION_KEPT_REASON };
        return refusalRecord(context.stateRoot, seed, 'resume-item-invalid', placed.reason, resumeItem?.id ?? null, nonce);
      }
      prompt = placed.value;
    }

    // A request that carries a conversation id is the only one whose prompt holds a conversation block, so only it may be cut.
    const conversationRequest = (request.kind === 'queued' || request.kind === 'resume') && (request.conversationId ?? '') !== '';

    if (prompt === null) {
      const built = buildBotPrompt({
        body: definition.body,
        specFolder,
        workingPlace,
        checkoutRoot: runsOutsideCheckout(kind) ? workDir : null,
        scheduled: request.kind === 'scheduled',
        memoryBlocks: memory.map(({ block }) => block),
        skillBlocks: renderSkillsPrompt(context.skilledTree, loadedSkills),
        requestPrompt,
        recovery: request.kind === 'queued' && request.recoveryOf !== undefined ? { runId: request.recoveryOf } : null,
        conversation: conversationRequest,
        agents,
      });
      if (!built.ok) {
        settleUnusedTree(seed, tree, false, context.checkoutRoot, env);
        return refusalRecord(context.stateRoot, seed, 'prompt-over-budget', built.detail ?? null, null, nonce);
      }
      prompt = built.value;
    } else {
      // A resumed run joins its prompt from the parked record and never through the builder, so the bound is checked here.
      const fitted = checkPromptBudget(prompt, 'resume', conversationRequest);
      if (!fitted.ok) {
        settleUnusedTree(seed, tree, parkedTree !== null && parkedTree.value !== null, context.checkoutRoot, env);
        return refusalRecord(context.stateRoot, seed, 'prompt-over-budget', fitted.detail ?? null, resumeItem?.id ?? null, nonce);
      }
      prompt = fitted.value;
    }

    // The tree's copy is written last before the child starts, so no earlier refusal leaves a
    // tree holding it, and the tree's own file is put back the moment the child is done.
    let treeOriginal: string | null | undefined;
    if (tree !== null) {
      const treeCopy = writeRunUtcpConfig({ runFolder: runFolderPath, worktree: tree.path });
      if (!treeCopy.ok) {
        settleUnusedTree(seed, tree, parkedTree !== null && parkedTree.value !== null, context.checkoutRoot, env);
        return refusalRecord(context.stateRoot, seed, 'apps-refused', `${treeCopy.reason}: ${treeCopy.detail ?? ''}`.trim(), null, nonce);
      }
      treeOriginal = treeCopy.value.treeOriginal;
    }

    // A kind that can name its harness session runs in one of its own, and a resumed run reopens the
    // session its parked run left, in the same folder, while the harness still holds it. Anything
    // else starts cold, which is the resumed prompt alone.
    let session: { id: string; phase: SessionPhase } | undefined;
    if (harnessSessionArgs(kind, runId, 'start') !== null) {
      const recovering = request.kind === 'queued' ? request.recoveryOf ?? null : null;
      // A recovery reopens the session of the run it recovers, so the child sees what that run had done.
      const parkedSession = resumeItem !== null
        ? parkedHarnessSession(context, resumeItem.runId)
        : recovering !== null ? recoveredHarnessSession(context, recovering, kind, workDir) : null;
      const reopen = parkedSession !== null
        && parkedSession.kind === kind
        && parkedSession.folder === workDir
        && harnessSessionHeld(kind, parkedSession.id, env);
      session = reopen ? { id: parkedSession.id, phase: 'resume' } : { id: sessionIdFor(runId), phase: 'start' };
      seed.harnessSession = { kind, id: session.id, resumed: reopen };
    }

    mkdirSync(evidence.receiptDir as string, { recursive: true, mode: STATE_DIR_MODE });
    seed.dispatchedAt = new Date().toISOString();
    observe(seed, 'dispatching', 'running', { model: posture.value.posture.model, sandbox: posture.value.posture.sandbox });
    // The control timer reads two things while the child works: a stop request an operator wrote
    // beside the lease for this run, and, for a bot that declares a stall bound, how long the
    // child has written nothing, neither to its output log nor to stderr. Either ends the child's group through the abort signal,
    // and the run is recorded under its own reason rather than as the crash the kill would read as.
    const control = new AbortController();
    let ended: { reason: string; class: FailureClass; detail: string } | null = null;
    const asked = readStopRequest(lease, runId);
    if (asked !== null) ended = { reason: STOPPED_BY_OPERATOR, class: 'operator', detail: `by ${asked.by}` };
    const stallMs = definition.stallMinutes === null ? null : definition.stallMinutes * minuteMs;
    const stdoutLog = join(runFolderPath, 'stdout.log');
    let lastSize = -1;
    let lastGrowth = Date.now();
    const controlTimer = setInterval(() => {
      if (ended !== null) return;
      const stop = readStopRequest(lease, runId);
      if (stop !== null) {
        ended = { reason: STOPPED_BY_OPERATOR, class: 'operator', detail: `by ${stop.by}` };
        control.abort();
        return;
      }
      if (stallMs === null) return;
      let size = 0;
      try {
        size = statSync(stdoutLog).size;
      } catch {
        size = 0;
      }
      if (size !== lastSize) {
        lastSize = size;
        lastGrowth = Date.now();
      } else if (Date.now() - lastGrowth >= stallMs) {
        ended = { reason: STALLED, class: 'environment', detail: `no output for ${Math.round((Date.now() - lastGrowth) / 1000)} s` };
        control.abort();
      }
    }, input.controlPollMs ?? CONTROL_POLL_MS);
    controlTimer.unref();
    let outcome: DispatchOutcome;
    try {
      // A stop that landed before the child started ends the run here, with no child.
      outcome = ended !== null ? { clean: false, reason: null, detail: null, class: null, runnerExit: 0, stdout: '', stderr: '', elapsedMs: 0, dispatched: false } : await dispatchHeadless({
        executor: posture.value.executor,
        prompt,
        cwd: workDir,
        runId,
        parentEnv: env,
        boundSeconds,
        boundIsBudget,
        stateLogPath: join(evidence.ledgerDir as string, 'state.jsonl'),
        receiptDir: evidence.receiptDir as string,
        stdoutLogPath: join(runFolderPath, 'stdout.log'),
        extraEnv: { UTCP_CONFIG_FILE: utcp.value.path, ...secretEnv, ...cursorEnv },
        ...(input.buildCommand !== undefined ? { buildCommand: input.buildCommand } : {}),
        ...(input.guard !== undefined ? { guard: input.guard } : {}),
        ...(session !== undefined ? { session } : {}),
        abortSignal: control.signal,
        // A child that reports on stderr is working even while its stdout log stands still.
        onActivity: () => {
          lastGrowth = Date.now();
        },
        // The child outlives this process if it dies, so the side file names it for the drain that comes next.
        // The child is named before its start token is read, because that read runs `ps` and can
        // take seconds: a run that dies inside it has still left the child where a drain looks. A
        // child with no token is judged by its group alone, which only a live group passes.
        onSpawn: (pid) => {
          const deadline = new Date(Date.now() + boundSeconds * 1000 + DISPATCH_KILL_GRACE_MS).toISOString();
          const record = (startToken: string | null): void => {
            const child: RunChild = { pid, pgid: pid, startToken, deadline };
            try {
              writeStateAtomic(sidePath, { ownerPid: process.pid, acquireNonce: nonce, seed, child } satisfies LeaseSideFile);
            } catch {
              // A side file that cannot be rewritten keeps its last form, and the run goes on.
            }
          };
          record(null);
          const startToken = processStartToken(pid);
          if (startToken !== null) record(startToken);
        },
      });
    } finally {
      clearInterval(controlTimer);
      if (tree !== null && treeOriginal !== undefined) restoreTreeUtcpConfig(tree.path, treeOriginal);
    }
    const why = ended as { reason: string; class: FailureClass; detail: string } | null;
    if (why !== null) outcome = { ...outcome, clean: false, reason: why.reason, class: why.class, detail: why.detail };

    // The builder resolved the agent a read-only OpenCode child would run and found a
    // write action left open, so no child was started: a refusal, not a failed run.
    if (outcome.reason === READ_ONLY_UNCONFINED) {
      // The tree was made before the builder could refuse, and no child touched it.
      settleUnusedTree(seed, tree, parkedTree !== null && parkedTree.value !== null, context.checkoutRoot, env);
      return refusalRecord(context.stateRoot, seed, 'read-only-unconfined', outcome.detail, null, nonce);
    }

    const postRunCauses: PostRunCause[] = [];
    // The scan runs before anything reads the child's output, so the answer text, the decision
    // marker and the delivery message all come from the redacted copy.
    const scanned = scanRunOutput(known, outcome, [runFolderPath, evidence.receiptDir as string], runFolderPath);
    outcome = { ...outcome, stdout: scanned.stdout, stderr: scanned.stderr };
    if (scanned.stderr !== '') process.stderr.write(scanned.stderr);
    if (scanned.cause !== null) postRunCauses.push(scanned.cause);

    // A timeout or budget stop keeps its class even when the child asked a question first,
    // and so does a Vibe run whose own record says it did not finish.
    const stopped = outcome.reason === 'timeout'
      || outcome.reason === 'maxDurationReached'
      || outcome.reason === STOPPED_BY_OPERATOR
      || outcome.reason === STALLED
      || outcome.reason === VIBE_RUN_UNFINISHED
      || outcome.runnerExit !== 0;
    const decoded = outcome.dispatched && !stopped ? finalAnswerText(kind, outcome.stdout) : null;
    // The decoded answer is checked again, because decoding a JSON stream can turn an escaping
    // no scan form predicted back into the stored value.
    const answerScan = decoded === null ? null : scanAnswer(known, decoded);
    const answer = answerScan === null ? null : answerScan.text;
    if (answerScan !== null && answerScan.stretches > 0) {
      const names = [...new Set(answerScan.names)].sort();
      const at = postRunCauses.findIndex((row) => row.cause === 'secret-in-output');
      const prior = at === -1 ? null : (postRunCauses[at] as PostRunCause);
      if (prior === null) {
        postRunCauses.push({ cause: 'secret-in-output', names, detail: `${answerScan.stretches} stretches in answer` });
      } else {
        postRunCauses[at] = {
          ...prior,
          names: [...new Set([...prior.names, ...names])].sort(),
          detail: prior.detail === null ? 'answer' : `${prior.detail}, answer`,
        };
      }
    }
    const signal = answer !== null ? parseDecisionMarker(answer) : { kind: 'none' as const };

    let exit: RunRecord['exit'];
    let result: RunOutcome;
    if (signal.kind === 'question') {
      const classified = classifyAction(signal.question);
      if (!classified.ok) {
        // A declaration outside the seven kinds is the bot's own mistake, so the run fails rather than parks.
        exit = { reason: 'action-kind-invalid', class: 'author', needsYouItemId: null, refusal: null };
        result = { kind: 'failed', reason: exit.reason, class: 'author', runId, recordPath: null, recursionGuard: false };
        observe(seed, 'action-kind', 'refused', { detail: classified.detail ?? null });
      } else {
        const created = new Date();
        // The ladder reads the grant store first, so a live grant for this bot and kind answers for the operator.
        // A grant answers approve, which is no option of a choice question, so it answers only a question with none.
        // It answers only a kind the question's own words name, so a bot's declaration cannot lift an unplaceable
        // question into a granted kind, and only when the words name that one kind alone, in any inflected form: a
        // question that also names another kind asks for an action the grant was never given for, so it goes to the operator.
        const named = mentionedKinds(signal.question);
        // Every kind the bot declared must be the granted kind too, so a second token cannot ask for another action.
        const declaredOnly = declaredKinds(signal.question).every((declared) => declared === classified.value);
        const checked =
          (signal.options === null || signal.options.length === 0) &&
          wordKind(signal.question) === classified.value &&
          named.length === 1 &&
          declaredOnly &&
          // A word that also has a common sense outside its kind classifies the question but never earns it a grant.
          grantKinds(signal.question).includes(classified.value)
            ? checkStandingGrant(context.stateRoot, context.identity, input.botId, classified.value, created)
            : { decision: decideApproval({ kind: classified.value }), grant: null };
        // A chat-started run names its conversation on the item, so the resumed answer is appended where the person asked.
        const conversationId = request.kind === 'queued' || request.kind === 'resume' ? request.conversationId ?? null : null;
        // The chat and the message it answers travel on the item too, so its resume answers that chat and only while that message stands.
        const replyTarget = request.kind === 'queued' || request.kind === 'resume' ? request.delivery ?? null : null;
        const askedMessageId = request.kind === 'resume'
          ? request.askedMessageId ?? null
          : request.kind === 'queued' && request.source === CHAT_SOURCE && (request.eventKey ?? '').startsWith(`${CHAT_SOURCE}:`) ? (request.eventKey as string).slice(CHAT_SOURCE.length + 1) : null;
        const item: NeedsYouItem = {
          id: runId,
          runId,
          botId: input.botId,
          identity: context.identity,
          question: signal.question,
          options: signal.options,
          createdAt: created.toISOString(),
          expiresAt: needsYouExpiry(created, context.config.needsYou.expiryDays),
          evidence: [evidence.runFolder, evidence.ledgerDir, evidence.receiptDir, evidence.observabilityStream].filter(
            (entry): entry is string => entry !== null,
          ),
          prompt,
          specFolder,
          answer: null,
          resumeRequestId: null,
          grants: {
            kind: classified.value,
            action: clipAction(signal.question),
            rung: checked.decision.rung,
            scope: null,
            grantedBy: null,
            grantedAt: null,
          },
          ...(conversationId !== null ? { conversationId } : {}),
          ...(replyTarget !== null ? { replyTarget } : {}),
          ...(askedMessageId !== null ? { askedMessageId } : {}),
        };
        const written = writeNeedsYouItem(context.stateRoot, item);
        if (written.ok) {
          writeGenerationStamp(context.stateRoot, context.identity);
          if (checked.grant !== null) {
            const granted = answerByGrant({
              stateRoot: context.stateRoot,
              item,
              grant: checked.grant,
              checkoutRoot: context.checkoutRoot,
              enqueue: enqueueRequest,
              now: created,
            });
            if (granted.ok) {
              // The grant answered for the operator, so no notice asks them to decide, on a chat or anywhere else.
              seed.delivery = null;
              seed.replyTarget = null;
              // The record names who answered, as it does after an operator's answer: the operator who gave the grant.
              seed.answeredBy = checked.grant.grantedBy;
            }
            observe(seed, 'standing-grant', granted.ok ? 'applied' : 'refused', granted.ok ? { grantId: checked.grant.grantId } : { grantId: checked.grant.grantId, reason: granted.reason });
          }
          exit = { reason: AWAITING_DECISION, class: 'operator', needsYouItemId: runId, refusal: null };
          result = { kind: 'awaiting-decision', runId, recordPath: null, itemId: runId };
        } else {
          // A parked run must point at an item that exists; without one it is the runner's failure.
          const reason = `needs-you-item-refused:${written.reason}`;
          exit = { reason, class: 'hub', needsYouItemId: null, refusal: null };
          result = { kind: 'failed', reason, class: 'hub', runId, recordPath: null, recursionGuard: false };
        }
      }
    } else if (signal.kind === 'empty') {
      exit = { reason: 'decision-marker-empty', class: 'author', needsYouItemId: null, refusal: null };
      result = { kind: 'failed', reason: exit.reason, class: 'author', runId, recordPath: null, recursionGuard: false };
    } else if (outcome.clean) {
      exit = { reason: STOP.converged as string, class: null, needsYouItemId: null, refusal: null };
      result = { kind: 'completed', runId, recordPath: null, answer };
      // A run that says it succeeded is checked by the bot's own postcheck, in the folder it worked in, with
      // the precheck's environment and bound. Only the exit code counts. A failed check is the bot's failure
      // and counts toward the streak; the work it did stays on disk, so its request is never run again.
      if (definition.postcheck !== null) {
        const checked = await runPrecheck(definition.postcheck, workDir, env, input.precheckTimeoutMs ?? PRECHECK_TIMEOUT_MS);
        const passed = checked === null || checked.cause === 'precheck-silent';
        if (!passed) {
          exit = { reason: POSTCHECK_FAILED, class: 'author', needsYouItemId: null, refusal: null, detail: checked.detail };
          result = { kind: 'failed', reason: POSTCHECK_FAILED, class: 'author', runId, recordPath: null, recursionGuard: false };
        }
        observe(seed, 'postcheck', passed ? 'passed' : 'failed', passed ? {} : { detail: checked.detail });
      }
      // A completed run that found nothing worth telling keeps quiet to its targets, and its record says so.
      if (result.kind === 'completed' && answer !== null && parseNoUpdateMarker(answer)) seed.noUpdate = true;
    } else {
      const reason = outcome.reason ?? 'error';
      exit = { reason, class: outcome.class, needsYouItemId: null, refusal: null, ...(DETAILED_EXITS.has(reason) && outcome.detail !== null ? { detail: outcome.detail } : {}) };
      result = { kind: 'failed', reason, class: outcome.class, runId, recordPath: null, recursionGuard: outcome.runnerExit === EXIT_CODES.recursionGuard };
    }

    // One result event per run, keyed by the run id. A failed write is
    // retried by re-sending this same event; the run is never dispatched twice.
    const event = resultLedger.value.prepare({
      runId,
      botId: input.botId,
      reason: exit.reason,
      class: exit.class,
      needsYouItemId: exit.needsYouItemId,
    });
    const sent = await sendResultEvent(resultLedger.value, event);
    let resultEventId: string | null = resultEventKey(runId);
    if (!sent.ok) {
      resultEventId = null;
      // A parked run's item still holds the bot, so the failed exit keeps naming it.
      exit = { reason: RESULT_EVENT_UNRECORDED, class: 'hub', needsYouItemId: exit.needsYouItemId, refusal: null };
      result = { kind: 'failed', reason: exit.reason, class: 'hub', runId, recordPath: null, recursionGuard: false };
      observe(seed, 'result-event-unrecorded', 'stopped', { detail: sent.reason, attempts: sent.attempts });
    }
    // Only a completed run moves the cursor, so a failed or parked run leaves the next run where the last completed one stopped.
    if (definition.cursor && result.kind === 'completed' && answer !== null) {
      const cursor = lastCursorLine(answer);
      if (cursor !== null) {
        try {
          writeBotCursor(context.stateRoot, context.identity, input.botId, cursor, runId);
        } catch (error: unknown) {
          observe(seed, 'cursor-unwritten', 'stopped', { detail: error instanceof Error ? error.message : String(error) });
        }
      }
    }
    // Only a completed run may propose a fact. A run that parked a question or failed has not
    // finished its work, so a fact it names may be about work it did not do. A second line is ignored.
    const remember = result.kind === 'completed' && answer !== null ? parseRememberMarker(answer) : { kind: 'none' as const };
    if (remember.kind === 'remember') {
      const fact = collapseText(remember.fact);
      if (!(MEMORY_TYPES as readonly string[]).includes(remember.type) || fact === '') {
        // The type is never guessed, because a guessed type is a wrong fact about where the fact came from.
        postRunCauses.push({ cause: 'remember-type-invalid', names: [], detail: null });
      } else if (fact.length > MEMORY_LIMITS.text) {
        // A cut fact reads as a whole one, so an over-long fact is reported and never cut to fit.
        postRunCauses.push({ cause: 'remember-fact-too-long', names: [], detail: String(fact.length) });
      } else {
        const match = findSecretLiteral(fact, known);
        if (match !== null) {
          postRunCauses.push({ cause: 'memory-proposal-secret', names: [match.name], detail: null });
        } else {
          const created = new Date();
          const question = `Remember this fact for ${input.botId}: ${fact}`;
          const classified = classifyAction(question);
          if (!classified.ok) {
            observe(seed, 'memory-proposal', 'refused', { reason: classified.reason });
          } else {
            // The item carries the reserved memory-proposals sentinel as its bot, so it names a review queue and holds no bot.
            const proposal: NeedsYouItem = {
              id: runId,
              runId,
              botId: MEMORY_PROPOSALS_BOT_ID,
              identity: context.identity,
              question,
              options: ['confirm', 'reject'],
              createdAt: created.toISOString(),
              expiresAt: needsYouExpiry(created, context.config.needsYou.expiryDays),
              evidence: [evidence.runFolder].filter((entry): entry is string => entry !== null),
              prompt,
              specFolder,
              answer: null,
              resumeRequestId: null,
              grants: {
                kind: classified.value,
                action: clipAction(question),
                rung: decideApproval({ kind: classified.value }).rung,
                scope: null,
                grantedBy: null,
                grantedAt: null,
              },
              kind: 'memory-proposal',
              proposalType: remember.type as MemoryType,
              proposalFact: fact,
              proposalBotId: input.botId,
            };
            const written = writeNeedsYouItem(context.stateRoot, proposal);
            if (written.ok) writeGenerationStamp(context.stateRoot, context.identity);
            else observe(seed, 'memory-proposal', 'refused', { reason: written.reason });
          }
        }
      }
      observe(seed, 'remember', postRunCauses.length > 0 ? 'refused' : 'proposed', postRunCauses.length > 0 ? { cause: postRunCauses[0]?.cause } : {});
    }
    if (tree !== null && seed.evidence.worktree && exit.needsYouItemId !== null) {
      // The answer resumes this run in this same tree, so the tree waits with the item.
      seed.evidence.worktree = { ...seed.evidence.worktree, disposition: 'kept', keptReason: AWAITING_DECISION_KEPT_REASON };
      observe(seed, 'worktree', 'kept', { reason: AWAITING_DECISION_KEPT_REASON });
    } else if (tree !== null && seed.evidence.worktree && parkedTree !== null && parkedTree.value !== null && !outcome.dispatched) {
      // A resumed run whose dispatch started no child keeps the tree its answer resumes in,
      // because the retry is refused without it.
      settleUnusedTree(seed, tree, true, context.checkoutRoot, env);
    } else if (tree !== null && seed.evidence.worktree) {
      const finished = finishBotWorktree(context.checkoutRoot, tree, env);
      const detail = [seed.evidence.worktree.detail, finished.detail].filter((part): part is string => part !== null && part !== '').join('; ');
      seed.evidence.worktree = { ...seed.evidence.worktree, disposition: finished.disposition, keptReason: finished.keptReason, detail: detail === '' ? null : detail };
      observe(seed, 'worktree', finished.disposition, { reason: finished.keptReason });
    }
    // The routine's until_check runs only after a completed run, in the bound checkout or the identity's
    // state folder when the checkout is gone, with the precheck's own environment and bound.
    let until: UntilObservation | null = null;
    const untilCheck = definition.routine?.untilCheck ?? null;
    if (result.kind === 'completed' && untilCheck !== null) {
      const cwd = existsSync(context.checkoutRoot) ? context.checkoutRoot : identityStatePaths(context.stateRoot, context.identity).base;
      const checked = await runPrecheck(untilCheck, cwd, env, input.precheckTimeoutMs ?? PRECHECK_TIMEOUT_MS);
      // The helper reports a printed [SILENT] marker as precheck-silent, but for this check only the exit code counts.
      const met = checked === null || checked.cause === 'precheck-silent';
      until = { met };
      if (met) {
        recordUntilOutcome(context.stateRoot, context.identity, input.botId, true);
        setSwitch(context.stateRoot, context.identity, input.botId, 'completed');
      }
      observe(seed, 'until-check', met ? 'met' : 'not-met', checked !== null && !met ? { detail: checked.detail } : {});
      // An unmet until with a continue count queues the next run of its series now rather than at the next
      // slot. The key names the series and the count, so a series is queued at most once per count.
      const continues = definition.routine?.continues ?? null;
      if (!met && continues !== null) {
        const current = continuationSeries(context, request, resumeItem);
        const next = { root: current?.root ?? runId, count: (current?.count ?? 0) + 1 };
        if (next.count <= continues) {
          const built = buildRequest({
            workflowId: input.botId,
            source: CONTINUE_SOURCE,
            key: `${CONTINUE_SOURCE}:${next.root}:${next.count}:${runId}`,
            origin: `run:${runId}`,
            target: { identity: context.identity, path: context.checkoutRoot },
          });
          const sent = built.ok ? enqueueRequest(context.stateRoot, built.value) : built;
          observe(seed, 'until-continue', sent.ok ? 'queued' : 'refused', sent.ok ? { request: sent.value.requestId, count: next.count } : { reason: sent.reason });
        }
      }
    }
    // The streak is read only for a failed run, so a fire that completes or is refused never lists the records.
    let failureCount = 0;
    // An operator's stop, a stall and a queued run's provider outage are not the bot's failure, so none counts or tells anyone about a streak.
    const counted = result.kind === 'failed' && !streakExempt(result.reason, request.kind === 'queued' || request.kind === 'resume');
    if (counted) {
      failureCount = failureStreak(context.stateRoot, context.identity, input.botId, context.config.fatigueThreshold) + 1;
      // A first notice that never went out leaves the streak untold, so this failure tells its targets again.
      // The count that reaches the fatigue threshold is untold as well, so the failure that stops the bot
      // tells its targets instead of passing as one more quiet repeat.
      const told = failureCount > 1 && failureCount < context.config.fatigueThreshold && streakWasTold(context.stateRoot, context.identity, input.botId, context.config.fatigueThreshold);
      seed.failureStreak = told ? failureCount : 1;
    }
    observe(seed, 'terminal', 'stopped', {
      reason: exit.reason,
      duration_ms: outcome.elapsedMs,
      ...(outcome.detail !== null ? { detail: outcome.detail } : {}),
    });
    const recordPath = writeTerminal(
      context.stateRoot,
      buildRecord(seed, exit, {
        leaseNonce: nonce,
        resultEventId,
        iterations: outcome.dispatched ? 1 : 0,
        elapsedMs: outcome.elapsedMs,
        until,
        postRunCauses,
      }),
    );
    // The streak counts this run, so the rule is read after its record is written. A refused
    // evaluation leaves the bot running, which is the side a later failed run repairs.
    if (counted) {
      const fatigue = evaluateFatigue({
        stateRoot: context.stateRoot,
        identity: context.identity,
        botId: input.botId,
        runId,
        prompt,
        expiryDays: context.config.needsYou.expiryDays,
        threshold: context.config.fatigueThreshold,
      });
      if (fatigue.ok && fatigue.value !== null) {
        writeGenerationStamp(context.stateRoot, context.identity);
        observe(seed, 'fatigue', 'disabled', { item: fatigue.value });
      }
      // A local-only bot has no channel, so its first failure in a row is told once in the inbox.
      if (failureCount === 1 && definition.delivery.mode === 'local-only') {
        const notice = raiseFailureNotice({
          stateRoot: context.stateRoot,
          identity: context.identity,
          botId: input.botId,
          runId,
          reason: exit.reason,
          prompt,
          expiryDays: context.config.needsYou.expiryDays,
        });
        if (notice.ok && notice.value !== null) {
          writeGenerationStamp(context.stateRoot, context.identity);
          observe(seed, 'failure-notice', 'raised', { item: notice.value });
        }
      }
    }
    return { ...result, recordPath };
  } catch (error: unknown) {
    const tree = seed.evidence.worktree;
    if (tree !== undefined && tree !== null && tree.disposition === 'active') {
      // A throw may land mid-edit, so the tree is kept for the operator, never removed.
      seed.evidence.worktree = { ...tree, disposition: 'kept', keptReason: 'runner-error', detail: null };
    }
    return closeThrownRun(context.stateRoot, seed, nonce, error);
  } finally {
    if (heartbeat !== null) clearInterval(heartbeat);
    try {
      // A stop request names one run, so this run's own is removed with it and no later run reads it.
      if (readStopRequest(lease, runId) !== null) rmSync(stopFile(lease), { force: true });
    } catch {
      // A stop file left behind names a run that has ended, so no later run reads it as its own.
    }
    try {
      rmSync(sidePath, { force: true });
    } catch {
      // A side file that cannot be removed must not keep the lease held.
    }
    releaseLoopLock(lease, process.pid, nonce ?? undefined);
  }
}
