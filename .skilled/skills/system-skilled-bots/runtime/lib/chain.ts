// ───────────────────────────────────────────────────────────────────
// MODULE: Declared Chain
// ───────────────────────────────────────────────────────────────────
//
// A workflow file names the steps of a chain, each step listing the steps it
// needs. The drain follows that chain only when the file's sha256 equals the
// one an operator approved, so a file edited after approval stops the chain
// there instead of running steps nobody approved. A chain run starts when the
// first step of a workflow completes, and its id is that run's id. A step is
// ready when every step it needs has completed in the same chain run. One
// chain run starts at most CHAIN_STEP_CAP steps and a step starts at most once
// per chain run, so a cycle or a repeated completion cannot run a step twice.
// This module starts and queues nothing: the drain is the only actor, and a
// bot run never reaches the queue. Every read and rewrite of one chain run's
// progress happens under that chain run's lock, so two drains never lose each
// other's completed step.

import { closeSync, lstatSync, mkdirSync, openSync, readFileSync, renameSync, rmSync, statSync, writeSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';

import { digestOf } from './approval.js';
import { BOT_ID_PATTERN } from './definition.js';
import { identityStatePaths, isSafeSegment, STATE_DIR_MODE, STATE_FILE_MODE, writeStateFile } from './state-root.js';
import { listWorkflowFiles, parseWorkflow, workflowIdOf, WORKFLOW_FILE_SUFFIX } from './workflow.js';

import type { Result } from './repo-config.js';
import type { Workflow, WorkflowStep } from './workflow.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The most steps one chain run starts, the first step included. */
export const CHAIN_STEP_CAP = 8;

/** The request source of every step the drain queues for a chain. */
export const CHAIN_SOURCE = 'chain';

/** The workflow, chain run and step one chain request belongs to. */
export interface ChainLink {
  workflowId: string;
  chainRunId: string;
  stepId: string;
}

/** What one chain run has started and what it has finished. */
export interface ChainProgress {
  schemaVersion: 1;
  workflowId: string;
  chainRunId: string;
  /** The step ids this chain run has started or queued, the first step included. */
  started: string[];
  /** The step ids whose run completed. */
  completed: string[];
}

/** Why a chain plans no step: no approval for the file, or a file edited after one. */
export type ChainRefusal = 'chain-unapproved' | 'chain-hash-drift';

/**
 * What one chain run may start next. `ready` holds the steps to queue now, in
 * file order. `capped` holds ready steps refused because the chain run reached
 * CHAIN_STEP_CAP, so a caller can tell a capped step from one still waiting.
 */
export type ChainPlan =
  | { ok: true; ready: WorkflowStep[]; capped: WorkflowStep[] }
  | { ok: false; reason: ChainRefusal };

/** What a plan rests on: the workflow, the digest an operator approved and the progress so far. */
export interface ChainPlanInput {
  workflow: Workflow;
  fileDigest: string | null;
  approvedDigest: string | null;
  progress: Pick<ChainProgress, 'started' | 'completed'>;
}

/** One workflow file read once, with the digest of the bytes it was parsed from. */
export interface WorkflowRead {
  workflow: Workflow;
  digest: string;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry: unknown) => typeof entry === 'string');
}

// ───────────────────────────────────────────────────────────────────
// 2. FILES & KEYS
// ───────────────────────────────────────────────────────────────────

/**
 * The file one workflow lives in, beside the bot folders of a checkout.
 *
 * @param checkoutRoot - The checkout the workflow belongs to.
 * @param workflowId - The workflow id.
 * @returns The path, whether or not the file is there.
 */
export function workflowFilePath(checkoutRoot: string, workflowId: string): string {
  return join(checkoutRoot, 'bots', `${workflowId}${WORKFLOW_FILE_SUFFIX}`);
}

/**
 * Read one workflow file once and return the parsed workflow beside the
 * digest of those same bytes, so a plan never rests on bytes nobody hashed.
 * A link or a file that is not a regular file is refused, as the workflow
 * reader refuses it, because a link could point anywhere.
 *
 * @param path - The workflow file.
 * @returns The workflow and its digest, or the workflow reader's refusal.
 */
export function readWorkflowWithDigest(path: string): Result<WorkflowRead> {
  let bytes: Buffer;
  try {
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) return { ok: false, reason: 'file-invalid', detail: 'symlink' };
    if (!stat.isFile()) return { ok: false, reason: 'file-invalid', detail: 'not a regular file' };
    bytes = readFileSync(path);
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    return { ok: false, reason: 'file-invalid', detail: code ?? 'unreadable' };
  }
  const id = workflowIdOf(basename(path));
  if (id === null) return { ok: false, reason: 'file-invalid', detail: `expected a name ending in ${WORKFLOW_FILE_SUFFIX}` };
  const parsed = parseWorkflow(bytes.toString('utf8'), id);
  if (!parsed.ok) return parsed;
  return { ok: true, value: { workflow: parsed.value, digest: digestOf(bytes) } };
}

/**
 * The idempotency key of one step of one chain run, so the queue's seen marker
 * refuses that step a second time.
 *
 * @param workflowId - The workflow the step belongs to.
 * @param chainRunId - The chain run the step belongs to.
 * @param stepId - The step.
 * @returns The key.
 */
export function chainKey(workflowId: string, chainRunId: string, stepId: string): string {
  return `chain:${workflowId}:${chainRunId}:${stepId}`;
}

/**
 * Split a chain key back into the link it was made from.
 *
 * @param key - A key a chain request carries.
 * @returns The link, or null when the key was not made by `chainKey`.
 */
export function parseChainKey(key: string): ChainLink | null {
  const parts = key.split(':');
  if (parts.length !== 4) return null;
  const [prefix, workflowId, chainRunId, stepId] = parts;
  if (prefix !== 'chain') return null;
  if (!BOT_ID_PATTERN.test(workflowId) || !BOT_ID_PATTERN.test(stepId)) return null;
  if (!isSafeSegment(chainRunId)) return null;
  return { workflowId, chainRunId, stepId };
}

/**
 * The first step of a workflow when nothing blocks it, which is the step whose
 * completion starts a chain run. A first step that waits for another starts
 * nothing, because its own chain run could never begin.
 *
 * @param workflow - The parsed workflow.
 * @returns The first step, or null when the workflow has none or it needs another step.
 */
export function chainStartStep(workflow: Workflow): WorkflowStep | null {
  if (workflow.steps.length === 0) return null;
  const first = workflow.steps[0];
  return first.needs.length === 0 ? first : null;
}

/**
 * Every workflow of a checkout whose first step names one bot, in list order,
 * which is every chain a completion of that bot may start. A workflow that
 * does not read or parse is skipped, so one bad file stops no other chain.
 *
 * @param checkoutRoot - The checkout to read.
 * @param botId - The bot whose completion is being followed.
 * @returns Each workflow with the digest of the bytes it was parsed from, in the order the lister names their files.
 */
export function workflowsStartedBy(checkoutRoot: string, botId: string): WorkflowRead[] {
  const botsDir = join(checkoutRoot, 'bots');
  const started: WorkflowRead[] = [];
  for (const name of listWorkflowFiles(botsDir)) {
    const read = readWorkflowWithDigest(join(botsDir, name));
    if (!read.ok) continue;
    if (chainStartStep(read.value.workflow)?.bot === botId) started.push(read.value);
  }
  return started;
}

// ───────────────────────────────────────────────────────────────────
// 3. PROGRESS
// ───────────────────────────────────────────────────────────────────

/**
 * The progress file of one chain run of one workflow. The workflow and the
 * chain run together name the file, so the several workflows one run starts
 * never share progress and never overwrite each other. Throws
 * `chain-workflow-id-invalid` or `chain-run-id-invalid` on an unsafe id, the
 * rule every other state path applies. Creates nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param workflowId - The workflow the chain run follows.
 * @param chainRunId - The chain run, which is the id of the run that started it.
 * @returns The path, whether or not the file is there.
 */
export function chainRunFile(stateRoot: string, identity: string, workflowId: string, chainRunId: string): string {
  if (!BOT_ID_PATTERN.test(workflowId)) throw new Error('chain-workflow-id-invalid');
  if (!isSafeSegment(chainRunId)) throw new Error('chain-run-id-invalid');
  return join(identityStatePaths(stateRoot, identity).base, 'chains', workflowId, `${chainRunId}.json`);
}

/**
 * Read the progress of one chain run of one workflow. A file that is missing,
 * damaged, about another chain run or naming another workflow reads as null,
 * which plans nothing rather than starting a step twice.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param workflowId - The workflow the chain run follows.
 * @param chainRunId - The chain run to read.
 * @returns The progress, or null when there is none to trust.
 */
export function readChainProgress(stateRoot: string, identity: string, workflowId: string, chainRunId: string): ChainProgress | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(readFileSync(chainRunFile(stateRoot, identity, workflowId, chainRunId), 'utf8'));
  } catch {
    return null;
  }
  if (!isPlainObject(parsed)) return null;
  if (parsed.schemaVersion !== 1) return null;
  if (parsed.workflowId !== workflowId) return null;
  if (parsed.chainRunId !== chainRunId) return null;
  if (!isStringArray(parsed.started) || !isStringArray(parsed.completed)) return null;
  return {
    schemaVersion: 1,
    workflowId,
    chainRunId,
    started: parsed.started,
    completed: parsed.completed,
  };
}

/**
 * Write the progress of one chain run by temp file and rename, owner-only.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param progress - The whole progress of the chain run, not a patch.
 */
export function writeChainProgress(stateRoot: string, identity: string, progress: ChainProgress): void {
  writeStateFile(chainRunFile(stateRoot, identity, progress.workflowId, progress.chainRunId), progress);
}

// ───────────────────────────────────────────────────────────────────
// 4. PLAN
// ───────────────────────────────────────────────────────────────────

/**
 * Plan the steps one chain run may start now. Nothing is planned without an
 * approved digest and a file that still hashes to it, so an unapproved or
 * edited workflow stops the chain. A step is a candidate when it is not
 * started and every step it needs has completed, and a step with no needs is
 * therefore a candidate whenever it is not started, which is how a second root
 * step joins a chain run. The first CHAIN_STEP_CAP started steps leave the
 * rest of the candidates capped.
 *
 * @param input - The workflow, the two digests and the progress of the chain run.
 * @returns The steps to queue, the capped steps, or a named refusal.
 */
export function planChain(input: ChainPlanInput): ChainPlan {
  if (input.approvedDigest === null) return { ok: false, reason: 'chain-unapproved' };
  if (input.fileDigest === null || input.fileDigest !== input.approvedDigest) {
    return { ok: false, reason: 'chain-hash-drift' };
  }

  const started = new Set(input.progress.started);
  const completed = new Set(input.progress.completed);
  const candidates = input.workflow.steps.filter(
    (step) => !started.has(step.id) && step.needs.every((name) => completed.has(name)),
  );

  const room = Math.max(0, CHAIN_STEP_CAP - input.progress.started.length);
  return { ok: true, ready: candidates.slice(0, room), capped: candidates.slice(room) };
}

// ───────────────────────────────────────────────────────────────────
// 5. LOCK
// ───────────────────────────────────────────────────────────────────

/** How long a drain waits for another drain's hold on one chain run before it gives up on that completion. */
export const CHAIN_LOCK_WAIT_MS = 10_000;

/** How long a waiting drain sleeps between tries. */
const CHAIN_LOCK_POLL_MS = 50;

/**
 * True when the lock's holder is gone, by either of two rules. A lock naming a
 * pid no process holds is gone, which is the ESRCH rule. A lock that cannot be
 * read or names no positive integer pid is gone only once its mtime is older
 * than CHAIN_LOCK_WAIT_MS, because a fresh empty lock may be a holder that has
 * not written its pid yet, so it is left alone. A lock whose stat fails is left
 * alone too.
 */
function lockHolderGone(lock: string): boolean {
  let pid: number;
  try {
    pid = Number.parseInt(readFileSync(lock, 'utf8').trim(), 10);
  } catch {
    pid = Number.NaN;
  }
  if (Number.isInteger(pid) && pid > 0) {
    try {
      process.kill(pid, 0);
      return false;
    } catch (error: unknown) {
      return (error as NodeJS.ErrnoException | null)?.code === 'ESRCH';
    }
  }
  try {
    return statSync(lock).mtimeMs < Date.now() - CHAIN_LOCK_WAIT_MS;
  } catch {
    return false;
  }
}

/**
 * Run `fn` while holding the lock of one chain run, so two drains never read
 * and rewrite its progress at once. The lock is the progress file's path plus
 * `.lock`, created exclusively, owner-only, holding the holder's pid. A lock
 * whose holder is gone is taken over by renaming it to a name only this waiter
 * uses, so of two waiters that both see a dead holder only the one whose rename
 * wins takes it over. When a live drain holds it past `waitMs`, `fn` never runs
 * and `fallback` comes back, so that one completion moves the chain on no
 * further. The lock is always removed after `fn`, whether it returns or throws.
 *
 * @param waitMs - How long to wait for the lock before giving up, CHAIN_LOCK_WAIT_MS by default.
 * @returns What `fn` returned, or `fallback` after the wait ran out.
 */
export function withChainLock<T>(stateRoot: string, identity: string, workflowId: string, chainRunId: string, fallback: T, fn: () => T, waitMs: number = CHAIN_LOCK_WAIT_MS): T {
  const lock = `${chainRunFile(stateRoot, identity, workflowId, chainRunId)}.lock`;
  mkdirSync(dirname(lock), { recursive: true, mode: STATE_DIR_MODE });
  const deadline = Date.now() + waitMs;
  const pause = new Int32Array(new SharedArrayBuffer(4));
  for (;;) {
    try {
      const fd = openSync(lock, 'wx', STATE_FILE_MODE);
      try {
        writeSync(fd, String(process.pid));
      } finally {
        closeSync(fd);
      }
      break;
    } catch (error: unknown) {
      if ((error as NodeJS.ErrnoException | null)?.code !== 'EEXIST') throw error;
    }
    if (lockHolderGone(lock)) {
      // Only one waiter can win the rename, so two waiters never both take over.
      const stale = `${lock}.${process.pid}.stale`;
      try {
        renameSync(lock, stale);
      } catch (error: unknown) {
        if ((error as NodeJS.ErrnoException | null)?.code !== 'ENOENT') throw error;
        continue;
      }
      rmSync(stale, { force: true });
      continue;
    }
    if (Date.now() >= deadline) return fallback;
    Atomics.wait(pause, 0, 0, CHAIN_LOCK_POLL_MS);
  }
  try {
    return fn();
  } finally {
    rmSync(lock, { force: true });
  }
}
