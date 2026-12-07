// ───────────────────────────────────────────────────────────────────
// MODULE: Setup Steps (the step engine and the setup record)
// ───────────────────────────────────────────────────────────────────
//
// A stopped setup must resume where it stopped without trusting its own
// record, so every run re-checks each step live and the record only says
// who did a step, what to undo and why it waits. The record is setup.json
// in the identity folder, written at 0600 under setup.lock beside it, and
// it holds secret names, never a value.
// Every write goes through one locked read and write, so two setups of
// one identity never lose each other's progress.

import { readFileSync } from 'node:fs';

import { withStateLock } from './channel.js';
import { setupFile, setupLockFile, writeStateFile } from './state-root.js';

import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The setup record's one schema version. */
export const SETUP_SCHEMA_VERSION = 1;

/** The record scope of the first-run setup of one repository, beside the `channel:<name>` scopes. */
export const FIRST_RUN_SCOPE = 'first-run';

/** Every state a setup step can end in. */
export const STEP_STATES = ['done', 'missing', 'manual', 'skipped', 'failed', 'unavailable'] as const;

/** One state a setup step can end in. */
export type StepState = (typeof STEP_STATES)[number];

/** Who put a step in its state: setup itself, or a live check that found it that way. */
export type StepBy = 'setup' | 'found';

/** What --remove reverses for a step setup itself did. */
export type StepUndo =
  | { kind: 'job'; id: string }
  | { kind: 'link'; channel: string }
  | { kind: 'secret'; name: string }
  | { kind: 'brew'; tool: string }
  | null;

/** One repository file a step wrote, so --remove deletes or trims it only while it still reads as setup left it. */
export interface FileUndo {
  /** The path relative to the checkout root, with forward slashes. */
  path: string;
  /** The sha256 hex digest of the bytes setup last wrote. */
  sha256: string;
  /** The top-level JSON keys setup added to a file that existed before, or absent when setup created the file. */
  keys?: string[];
}

/** What the record holds for one step. */
export interface StepEntry {
  /** The state the last check or apply left the step in. */
  state: StepState;
  /** Who did the step, or null when nobody did. */
  by: StepBy | null;
  /** When this entry was written, as an ISO timestamp. */
  at: string;
  /** Why the step is in its state, when there is something to say. */
  detail: string | null;
  /** What --remove reverses for the step, or null when setup left nothing to reverse. */
  undo: StepUndo;
  /** The repository files the step wrote, for a step setup did. Absent for every channel step. */
  files?: FileUndo[];
}

/** What the record holds for one scope. */
export interface ScopeRecord {
  /** When the scope's first entry was written, as an ISO timestamp. */
  startedAt: string;
  /** When the scope was last written, as an ISO timestamp. */
  updatedAt: string;
  /** One entry per step id. */
  steps: Record<string, StepEntry>;
}

/** The whole setup record, one scope per channel or subsystem. */
export interface SetupRecord {
  schemaVersion: 1;
  scopes: Record<string, ScopeRecord>;
}

/** Exit codes of the setup verbs. */
export const SETUP_EXIT = { done: 0, failed: 1, needsTty: 4, waiting: 5 } as const;

/** What a live check found. A check makes no network call, asks no question and writes nothing. */
export interface StepCheck {
  state: StepState;
  detail: string | null;
}

/** What an apply did. `waiting` stops the run until the operator acts (a declined yes, an empty prompt, an expired code). */
export interface StepApply {
  state: 'done' | 'skipped' | 'manual' | 'failed' | 'waiting';
  detail: string | null;
  undo?: StepUndo;
  /** The repository files this apply wrote. */
  files?: FileUndo[];
}

/** One step of a channel setup. */
export interface SetupStep {
  id: string;
  /** The exact commands a plan shows for this step while it is pending. Empty when the step runs none. */
  commands(): string[];
  check(): Promise<StepCheck>;
  apply(): Promise<StepApply>;
}

/** How a run of steps ended. */
export type RunOutcome =
  | { kind: 'done' }
  | { kind: 'waiting'; step: string; detail: string | null }
  | { kind: 'failed'; step: string; detail: string | null };

/** One row of a --check report. */
export interface CheckRow {
  id: string;
  state: StepState;
  by: StepBy | null;
  detail: string | null;
  commands: string[];
}

/** The --check --json document. */
export interface CheckDocument {
  version: 1;
  scope: string;
  steps: Array<{ id: string; state: StepState; by: StepBy | null; detail: string | null }>;
  next: string | null;
}

// ───────────────────────────────────────────────────────────────────
// 2. THE SETUP RECORD
// ───────────────────────────────────────────────────────────────────

/** The value a missing record file reads as. */
function emptySetupRecord(): SetupRecord {
  return { schemaVersion: SETUP_SCHEMA_VERSION, scopes: {} };
}

/** A refusal that names the record file, never its contents. */
function malformed(path: string): Result<SetupRecord> {
  return { ok: false, reason: 'setup-record-malformed', detail: path };
}

/** --remove reads this field of a known undo kind to build its undo command, so a record without it must be refused. */
const UNDO_FIELD_BY_KIND: Record<string, 'id' | 'channel' | 'name' | 'tool'> = {
  job: 'id',
  link: 'channel',
  secret: 'name',
  brew: 'tool',
};

/** A caller reads these fields without checking, so a wrong shape must be refused here rather than throw there. */
function isScopeShape(scopes: Record<string, unknown>): boolean {
  const isObject = (value: unknown): value is Record<string, unknown> =>
    typeof value === 'object' && value !== null && !Array.isArray(value);

  return Object.values(scopes).every((scope) => {
    if (!isObject(scope) || !isObject(scope.steps)) return false;
    return Object.values(scope.steps).every((entry) => {
      if (!isObject(entry)) return false;
      // Every entry carries its undo, null or a kind, because --remove reads undo.kind on each step setup did.
      if (!('undo' in entry)) return false;
      if (entry.undo !== null) {
        if (!isObject(entry.undo) || typeof entry.undo.kind !== 'string') return false;
        const field = UNDO_FIELD_BY_KIND[entry.undo.kind];
        if (field !== undefined) {
          const value: unknown = entry.undo[field];
          if (typeof value !== 'string' || value === '') return false;
        }
      }
      if (entry.files === undefined) return true;
      if (!Array.isArray(entry.files)) return false;
      return entry.files.every(
        (file) =>
          isObject(file) &&
          typeof file.path === 'string' &&
          typeof file.sha256 === 'string' &&
          (file.keys === undefined || (Array.isArray(file.keys) && file.keys.every((key) => typeof key === 'string'))),
      );
    });
  });
}

/**
 * Read the setup record of one identity.
 *
 * A missing file is an empty record. A file that does not parse, whose
 * schemaVersion is not the current one, whose scopes is not an object, or whose
 * scopes, steps, step entries, undo values or files lists do not have the
 * record's shape is a refusal, so a damaged record is never read as empty and
 * never replaced. A read writes nothing.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @returns The record, or a refusal that names the record file.
 */
export function readSetupRecord(stateRoot: string, identity: string): Result<SetupRecord> {
  const path = setupFile(stateRoot, identity);
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') return { ok: true, value: emptySetupRecord() };
    return malformed(path);
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return malformed(path);
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) return malformed(path);

  const file = parsed as { schemaVersion?: unknown; scopes?: unknown };
  if (file.schemaVersion !== SETUP_SCHEMA_VERSION) return malformed(path);
  const scopes = file.scopes;
  if (typeof scopes !== 'object' || scopes === null || Array.isArray(scopes)) return malformed(path);
  if (!isScopeShape(scopes as Record<string, unknown>)) return malformed(path);
  return { ok: true, value: { schemaVersion: SETUP_SCHEMA_VERSION, scopes: scopes as Record<string, ScopeRecord> } };
}

/**
 * Change one scope of the setup record under its lock.
 *
 * The record is read inside the lock, so two writers never lose an update. A
 * record that does not read is refused and nothing is written, because a
 * damaged record must never be replaced by one that forgot its undo. The
 * mutation receives the scope's current value, or null when the scope is new,
 * and returning null deletes the scope.
 *
 * A lock another setup still holds past the wait is refused as `setup-busy`
 * and names the lock file, so a caller reports a refusal instead of a throw
 * and never a write nobody proved safe.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param scope - The scope key, one per channel or subsystem.
 * @param mutate - Builds the scope's next value from its current one, or deletes it with null.
 * @returns The record as written, or the refusal that stopped the write.
 */
export function updateSetupScope(
  stateRoot: string,
  identity: string,
  scope: string,
  mutate: (current: ScopeRecord | null) => ScopeRecord | null,
): Result<SetupRecord> {
  const lockFile = setupLockFile(stateRoot, identity);
  try {
    return withStateLock(lockFile, () => {
      const read = readSetupRecord(stateRoot, identity);
      if (!read.ok) return read;

      const next = mutate(read.value.scopes[scope] ?? null);
      const scopes: Record<string, ScopeRecord> = { ...read.value.scopes };
      if (next === null) delete scopes[scope];
      else scopes[scope] = next;

      const written: SetupRecord = { schemaVersion: SETUP_SCHEMA_VERSION, scopes };
      writeStateFile(setupFile(stateRoot, identity), written);
      return { ok: true, value: written };
    });
  } catch (error: unknown) {
    if (error instanceof Error && error.message.startsWith('channel-busy')) {
      return { ok: false, reason: 'setup-busy', detail: lockFile };
    }
    throw error;
  }
}

/**
 * Remove one scope from the setup record under its lock. Nothing else in the
 * record changes.
 *
 * @param stateRoot - The resolved user-level state root.
 * @param identity - An `owner/name` identity.
 * @param scope - The scope key to remove.
 * @returns The record as written, or the read refusal that stopped the write.
 */
export function deleteSetupScope(stateRoot: string, identity: string, scope: string): Result<SetupRecord> {
  return updateSetupScope(stateRoot, identity, scope, () => null);
}

// ───────────────────────────────────────────────────────────────────
// 3. STEP ENGINE
// ───────────────────────────────────────────────────────────────────

/** Whether a state needs no further work. */
export function isSettled(state: StepState): boolean {
  return state === 'done' || state === 'skipped';
}

/** The entry a live check leaves. A step setup did keeps its provenance and its undo, so --remove still finds it. */
function checkedEntry(existing: StepEntry | null, check: StepCheck, at: string): StepEntry {
  if (existing !== null && existing.by === 'setup') {
    return {
      state: check.state,
      by: 'setup',
      at,
      detail: check.detail,
      undo: existing.undo,
      ...(existing.files === undefined ? {} : { files: existing.files }),
    };
  }
  return { state: check.state, by: 'found', at, detail: check.detail, undo: null };
}

/** The entry an apply leaves. A waited step is stored as manual and only a done step becomes setup's own. */
function appliedEntry(existing: StepEntry | null, apply: StepApply, at: string): StepEntry {
  const files = apply.files ?? existing?.files;
  return {
    state: apply.state === 'waiting' ? 'manual' : apply.state,
    by: apply.state === 'done' ? 'setup' : (existing?.by ?? null),
    at,
    detail: apply.detail,
    undo: apply.undo === undefined ? (existing?.undo ?? null) : apply.undo,
    ...(files === undefined ? {} : { files }),
  };
}

/** The scope value after one entry write. A new scope starts at the write and every write moves updatedAt. */
function withStep(
  current: ScopeRecord | null,
  stepId: string,
  at: string,
  entry: (existing: StepEntry | null) => StepEntry,
): ScopeRecord {
  return {
    startedAt: current?.startedAt ?? at,
    updatedAt: at,
    steps: { ...(current?.steps ?? {}), [stepId]: entry(current?.steps[stepId] ?? null) },
  };
}

/** One entry write, all of it decided under the record's lock. */
interface StepWrite {
  stateRoot: string;
  identity: string;
  scope: string;
  stepId: string;
  at: string;
  entry: (existing: StepEntry | null) => StepEntry;
}

/** Write one step's entry through the locked record update. */
function writeStep(write: StepWrite): Result<SetupRecord> {
  return updateSetupScope(write.stateRoot, write.identity, write.scope, (current) =>
    withStep(current, write.stepId, write.at, write.entry),
  );
}

/**
 * Run a scope's steps in order and record each one.
 *
 * A step the record calls done is still checked live, so a record that lies
 * about the host never skips work. The record never decides a state: only
 * `check` and `apply` do. A step that fails or waits stops the run, and the
 * next run starts from the same step after checking it again.
 *
 * The record is read once before the first step, because a step must not run
 * when its undo could not be written.
 *
 * @returns Done once every step settled, else the step that stopped the run.
 */
export async function runSteps(input: {
  stateRoot: string;
  identity: string;
  scope: string;
  steps: SetupStep[];
  now: () => Date;
}): Promise<RunOutcome> {
  if (input.steps.length === 0) return { kind: 'done' };

  const readable = readSetupRecord(input.stateRoot, input.identity);
  if (!readable.ok) return { kind: 'failed', step: input.steps[0].id, detail: readable.reason };

  for (const step of input.steps) {
    const check = await step.check();
    if (isSettled(check.state)) {
      const at = input.now().toISOString();
      const written = writeStep({
        stateRoot: input.stateRoot,
        identity: input.identity,
        scope: input.scope,
        stepId: step.id,
        at,
        entry: (existing) => checkedEntry(existing, check, at),
      });
      if (!written.ok) return { kind: 'failed', step: step.id, detail: written.reason };
      continue;
    }

    const apply = await step.apply();
    const at = input.now().toISOString();
    const written = writeStep({
      stateRoot: input.stateRoot,
      identity: input.identity,
      scope: input.scope,
      stepId: step.id,
      at,
      entry: (existing) => appliedEntry(existing, apply, at),
    });
    if (!written.ok) return { kind: 'failed', step: step.id, detail: written.reason };
    if (apply.state === 'failed') return { kind: 'failed', step: step.id, detail: apply.detail };
    if (apply.state === 'manual' || apply.state === 'waiting') {
      return { kind: 'waiting', step: step.id, detail: apply.detail };
    }
  }

  return { kind: 'done' };
}

/**
 * Check every step of a scope without running one and without writing anything.
 *
 * @param input - The scope, its steps and the state root to read the record from.
 * @returns One row per step, in step order, or the refusal that stopped the read.
 */
export async function checkSteps(input: {
  stateRoot: string;
  identity: string;
  scope: string;
  steps: SetupStep[];
}): Promise<Result<CheckRow[]>> {
  const record = readSetupRecord(input.stateRoot, input.identity);
  if (!record.ok) return record;

  const recorded = record.value.scopes[input.scope] ?? null;
  const rows: CheckRow[] = [];
  for (const step of input.steps) {
    const check = await step.check();
    const existing = recorded?.steps[step.id] ?? null;
    const by: StepBy | null = existing !== null ? existing.by : check.state === 'done' ? 'found' : null;
    rows.push({
      id: step.id,
      state: check.state,
      by,
      detail: check.detail,
      commands: isSettled(check.state) ? [] : step.commands(),
    });
  }
  return { ok: true, value: rows };
}

// ───────────────────────────────────────────────────────────────────
// 4. REPORTING
// ───────────────────────────────────────────────────────────────────

/**
 * The --check --json document. `next` is null once every row settled, so a reader never reprints a command.
 *
 * A caller whose step can never be done on this host, such as a screen build in a tree with no crate, passes a
 * predicate that also counts that state as settled.
 */
export function checkDocument(
  scope: string,
  rows: CheckRow[],
  next: string,
  settled: (state: StepState) => boolean = isSettled,
): CheckDocument {
  return {
    version: 1,
    scope,
    steps: rows.map((row) => ({ id: row.id, state: row.state, by: row.by, detail: row.detail })),
    next: rows.every((row) => settled(row.state)) ? null : next,
  };
}

/**
 * The exit code of a --check report: 0 once every step settled, else 1.
 *
 * A caller whose step can never be done on this host, such as a screen build in a tree with no crate, passes a
 * predicate that also counts that state as settled.
 */
export function checkExit(rows: CheckRow[], settled: (state: StepState) => boolean = isSettled): number {
  return rows.every((row) => settled(row.state)) ? SETUP_EXIT.done : SETUP_EXIT.failed;
}

/**
 * The exit code of a step run: 0 for done, 1 for failed and 5 for waiting.
 *
 * @param outcome - What the run returned.
 */
export function outcomeExit(outcome: RunOutcome): number {
  if (outcome.kind === 'done') return SETUP_EXIT.done;
  if (outcome.kind === 'failed') return SETUP_EXIT.failed;
  return SETUP_EXIT.waiting;
}

/**
 * What --remove reverses, walking the caller's step table backwards.
 *
 * Only a step setup itself did is in the plan, so a tool the operator already
 * had is never uninstalled, and a step with no recorded undo is never guessed.
 *
 * @param scope - The scope record to read.
 * @param order - Every step id of the channel, in table order.
 * @returns One plan entry per reversible step, newest first.
 */
export function removalPlan(scope: ScopeRecord, order: string[]): Array<{ id: string; undo: Exclude<StepUndo, null> }> {
  const plan: Array<{ id: string; undo: Exclude<StepUndo, null> }> = [];
  for (const id of [...order].reverse()) {
    const entry = scope.steps[id];
    if (entry === undefined || entry.by !== 'setup' || entry.undo === null) continue;
    plan.push({ id, undo: entry.undo });
  }
  return plan;
}
