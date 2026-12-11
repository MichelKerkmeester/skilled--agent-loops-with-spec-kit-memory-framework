// ───────────────────────────────────────────────────────────────────
// MODULE: BOT.md Definition
// ───────────────────────────────────────────────────────────────────
//
// A bot is one authored BOT.md: YAML frontmatter for the machine fields and
// a body for the standing instructions. The checker and the runner both
// import these predicates, so the field rules exist once. A defect comes
// back as a refusal with a named reason, never a throw, so a checker can
// report every bad file instead of stopping at the first.

import { lstatSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { parse as parseYaml } from 'yaml';

import { EXECUTOR_KINDS, executorConfigSchema } from '../../../system-deep-loop/runtime/lib/deep-loop/executor-config.js';

import { ISOLATION_VALUES } from './repo-config.js';
import { EVENT_FIELD_PATH_PATTERN } from './request-record.js';
import { parseRoutine, renderTrigger, routineDelivery } from './routine.js';
import { parseSkillList } from './skills.js';

import type { Isolation, RepoConfig, Result } from './repo-config.js';
import type { EventField } from './request-record.js';
import type { Routine } from './routine.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The trigger kinds a definition may declare. */
export const TRIGGER_KINDS = ['cron', 'queue', 'git-hook', 'manual', 'event'] as const;

/** One of the trigger kinds a definition may declare. */
export type TriggerKind = (typeof TRIGGER_KINDS)[number];

/** The sources an event start may name. A source outside this list is refused by name. */
export const EVENT_SOURCES = ['clickup'] as const;

/** One of the sources an event start may name. */
export type EventSource = (typeof EVENT_SOURCES)[number];

/** The most event types one event start may list. */
export const EVENT_TYPES_MAX = 20;

/** A trigger block, narrowed to the fields its kind carries. */
export type Trigger =
  | { kind: 'cron'; expression: string }
  | { kind: 'queue'; name: string }
  | { kind: 'git-hook' }
  | { kind: 'manual' }
  | { kind: 'event'; source: EventSource; events: string[]; field: EventField | null };

/** The deep-loop executor block. Keys past `kind` belong to the executor and pass through. */
export interface RuntimeBlock {
  kind: string;
  [key: string]: unknown;
}

/** Declared limits, in the deep-loop budget vocabulary. */
export interface Budget {
  maxIterations: number;
  maxDurationMinutes: number;
  timeoutSeconds: number;
}

/** Where a run's outcome is announced. */
export type Delivery =
  | { mode: 'local-only' }
  | { mode: 'targets'; targets: string[]; onFailure: string[] | null };

/** What the author declares the run may do; null means not declared. */
export interface Posture {
  isolation: Isolation | null;
  sandbox: string | null;
  secrets: string | null;
  /** The declared connector server names, null when the key is absent or null. */
  apps: string[] | null;
}

/** A parsed BOT.md, with every machine field resolved and the body kept as text. */
export interface BotDefinition {
  id: string;
  /** The name the bot is shown and addressed by beside its id, null when the key is absent. Uniqueness is the checker's. */
  alias: string | null;
  trigger: Trigger;
  /** The authored routine block, whose first start is `trigger`. Null for a bot that declares `trigger` itself. */
  routine: Routine | null;
  runtime: RuntimeBlock;
  budget: Budget;
  enabled: boolean;
  /** Whether the shared memory file and the bot's own reach its prompt. Absent reads as true. */
  memory: boolean;
  /** Whether a cron bot is handed the value of the last `[CURSOR] <value>` line its last completed run printed. Absent reads as false. */
  cursor: boolean;
  /** Whether a request whose drain died after its run had started is run again as a recovery, at most twice a day. Absent reads as false. */
  recovery: boolean;
  /** The skill folders whose SKILL.md this bot's prompt carries, in list order. Absent reads as none. */
  skills: string[];
  delivery: Delivery;
  posture: Posture;
  /** Command whose non-zero exit or `[SILENT]` output skips the run. */
  precheck: string | null;
  /** Command run in the working folder after a completed run, whose non-zero exit turns the run into a failure. */
  postcheck: string | null;
  /** Minutes a run's child may write nothing to its output before the run is ended as stalled. Null means no watchdog. */
  stallMinutes: number | null;
  /** Spec folder bound before dispatch. */
  specFolder: string | null;
  body: string;
}

/** The literal that sends nothing anywhere. */
export const LOCAL_ONLY = 'local-only';

/** The deep-loop runtime's own defaults: the research config, and the executor timeout. */
export const DEFAULT_BUDGET: Readonly<Budget> = Object.freeze({
  maxIterations: 10,
  maxDurationMinutes: 120,
  timeoutSeconds: 900,
});

/** The runtime block a definition gets when it declares none. */
/** Executor kinds whose child writes nothing on stdout or stderr until it ends, so `stall_minutes` cannot judge them. */
export const STALL_UNJUDGED_KINDS: ReadonlySet<string> = new Set(['native', 'cli-pi', 'cli-cursor', 'cli-devin', 'cli-mistral-vibe']);

export const DEFAULT_RUNTIME: Readonly<RuntimeBlock> = Object.freeze({ kind: 'native' });

/** Bot ids are label-safe: lowercase letters, digits and hyphens, no dots. */
export const BOT_ID_PATTERN = /^[a-z0-9][a-z0-9-]*$/;

/** An alias takes the id grammar, so `@<alias>` parses under the same address rule as `@<id>`. */
export const ALIAS_PATTERN = BOT_ID_PATTERN;

/** The longest alias a definition may declare, so it fits a sidebar cell. */
export const ALIAS_MAX = 32;

/** The longest secret name a definition may declare, the bound the vault's index keys keep. */
export const SECRET_NAME_MAX = 64;

const QUEUE_NAME_PATTERN = /^[a-z0-9][a-z0-9-]*$/;
const DOC_VERSION_PATTERN = /^\d+\.\d+\.\d+\.\d+$/;
const EVENT_TYPE_MAX_LENGTH = 128;
const EVENT_TYPE_PATTERN = /^[A-Za-z][A-Za-z0-9_.:-]*$/;
const EVENT_EQUALS_MAX_LENGTH = 256;

const FRONTMATTER_KEYS = new Set([
  'id',
  'alias',
  'trigger',
  'routine',
  'runtime',
  'budget',
  'enabled',
  'memory',
  'cursor',
  'recovery',
  'delivery',
  'isolation',
  'sandbox',
  'secrets',
  'apps',
  'skills',
  'precheck',
  'postcheck',
  'stall_minutes',
  'spec_folder',
  // The document edition sk-doc stamps on every authored asset, the template
  // included. It describes the file, not the bot, so it is checked and dropped.
  'version',
]);

const TRIGGER_KEYS: Record<TriggerKind, readonly string[]> = {
  cron: ['kind', 'expression'],
  queue: ['kind', 'name'],
  'git-hook': ['kind'],
  manual: ['kind'],
  event: ['kind', 'source', 'events', 'field'],
};

const FRONTMATTER = /^---\r?\n([\s\S]*?)\r?\n---(?:\r?\n|$)([\s\S]*)$/;

type Refusal = { ok: false; reason: string; detail?: string };

// ───────────────────────────────────────────────────────────────────
// 2. FIELD PREDICATES
// ───────────────────────────────────────────────────────────────────

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value.trim() !== '';
}

function isTargetList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every(nonEmptyString);
}

/** Whether a value names a trigger kind this hub knows. */
export function isTriggerKind(value: unknown): value is TriggerKind {
  return TRIGGER_KINDS.includes(value as TriggerKind);
}

/**
 * Validate an event start: a listed source, the event types it takes and at
 * most one field that must equal a value. An event start renders no schedule,
 * because the queue feeds it.
 */
function parseEventStart(raw: Record<string, unknown>): Result<Trigger> {
  if (typeof raw.source !== 'string' || !(EVENT_SOURCES as readonly string[]).includes(raw.source)) {
    return { ok: false, reason: 'routine-event-source-unknown', detail: `${String(raw.source)} is not one of ${EVENT_SOURCES.join(', ')}` };
  }
  const events = raw.events;
  if (
    !Array.isArray(events) ||
    events.length === 0 ||
    events.length > EVENT_TYPES_MAX ||
    !events.every((type: unknown) => typeof type === 'string' && type.length <= EVENT_TYPE_MAX_LENGTH && EVENT_TYPE_PATTERN.test(type))
  ) {
    return { ok: false, reason: 'trigger-events-invalid', detail: `expected 1 to ${EVENT_TYPES_MAX} event type names` };
  }
  let field: EventField | null = null;
  if (raw.field !== undefined && raw.field !== null) {
    if (!isPlainObject(raw.field)) return { ok: false, reason: 'trigger-field-invalid', detail: 'expected {path, equals}' };
    const unknown = Object.keys(raw.field).find((key) => key !== 'path' && key !== 'equals');
    if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: `trigger.field.${unknown}` };
    const { path, equals } = raw.field;
    if (typeof path !== 'string' || !EVENT_FIELD_PATH_PATTERN.test(path)) {
      return { ok: false, reason: 'trigger-field-invalid', detail: 'path: expected one to eight dotted segments of letters, digits, underscores or hyphens' };
    }
    if (!nonEmptyString(equals) || equals.length > EVENT_EQUALS_MAX_LENGTH) {
      return { ok: false, reason: 'trigger-field-invalid', detail: `equals: expected a non-empty string of at most ${EVENT_EQUALS_MAX_LENGTH} characters` };
    }
    field = { path, equals };
  }
  return { ok: true, value: { kind: 'event', source: raw.source as EventSource, events: [...(events as string[])], field } };
}

/** Validate a trigger block against its kind's fields. */
export function parseTrigger(raw: unknown): Result<Trigger> {
  if (raw === undefined || raw === null) return { ok: false, reason: 'missing-trigger' };
  if (!isPlainObject(raw)) return { ok: false, reason: 'trigger-invalid', detail: 'expected an object' };
  if (!isTriggerKind(raw.kind)) {
    return { ok: false, reason: 'trigger-kind-invalid', detail: `expected one of ${TRIGGER_KINDS.join(', ')}` };
  }
  const allowed = TRIGGER_KEYS[raw.kind];
  const unknown = Object.keys(raw).find((key) => !allowed.includes(key));
  if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: `trigger.${unknown}` };

  switch (raw.kind) {
    case 'cron':
      if (!nonEmptyString(raw.expression)) return { ok: false, reason: 'trigger-expression-missing' };
      return { ok: true, value: { kind: 'cron', expression: raw.expression.trim() } };
    case 'queue':
      if (typeof raw.name !== 'string' || !QUEUE_NAME_PATTERN.test(raw.name)) {
        return { ok: false, reason: 'trigger-name-invalid' };
      }
      return { ok: true, value: { kind: 'queue', name: raw.name } };
    case 'git-hook':
      return { ok: true, value: { kind: 'git-hook' } };
    case 'manual':
      return { ok: true, value: { kind: 'manual' } };
    case 'event':
      return parseEventStart(raw);
  }
}

function parseRuntime(raw: unknown): Result<RuntimeBlock> {
  if (raw === undefined) return { ok: true, value: { ...DEFAULT_RUNTIME } };
  if (!isPlainObject(raw) || !nonEmptyString(raw.kind)) {
    return { ok: false, reason: 'runtime-invalid', detail: 'expected an object with a kind' };
  }
  return { ok: true, value: { ...raw, kind: raw.kind } };
}

function parseBudget(raw: unknown): Result<Budget> {
  if (raw === undefined) return { ok: true, value: { ...DEFAULT_BUDGET } };
  if (!isPlainObject(raw)) return { ok: false, reason: 'budget-invalid', detail: 'expected an object' };
  const budget = { ...DEFAULT_BUDGET } as Record<string, number>;
  for (const [key, value] of Object.entries(raw)) {
    if (!(key in DEFAULT_BUDGET)) return { ok: false, reason: 'unknown-key', detail: `budget.${key}` };
    if (typeof value !== 'number' || !Number.isInteger(value) || value <= 0) {
      return { ok: false, reason: `budget.${key}-invalid`, detail: 'expected a positive integer' };
    }
    budget[key] = value;
  }
  return { ok: true, value: budget as unknown as Budget };
}

function parseDelivery(raw: unknown): Result<Delivery> {
  if (raw === undefined) return { ok: true, value: { mode: 'targets', targets: [], onFailure: null } };
  if (raw === LOCAL_ONLY) return { ok: true, value: { mode: 'local-only' } };
  if (!isPlainObject(raw)) {
    return { ok: false, reason: 'delivery-invalid', detail: `expected ${LOCAL_ONLY} or an object` };
  }
  const unknown = Object.keys(raw).find((key) => key !== 'targets' && key !== 'onFailure');
  if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: `delivery.${unknown}` };
  const targets = raw.targets ?? [];
  if (!isTargetList(targets)) return { ok: false, reason: 'delivery.targets-invalid' };
  const onFailure = raw.onFailure ?? null;
  if (onFailure !== null && !isTargetList(onFailure)) return { ok: false, reason: 'delivery.onFailure-invalid' };
  return { ok: true, value: { mode: 'targets', targets: [...targets], onFailure: onFailure === null ? null : [...onFailure] } };
}

function optionalString(raw: Record<string, unknown>, key: string): Result<string | null> {
  if (!(key in raw) || raw[key] === null) return { ok: true, value: null };
  if (!nonEmptyString(raw[key])) return { ok: false, reason: `${key}-invalid`, detail: 'expected a non-empty string' };
  return { ok: true, value: (raw[key] as string).trim() };
}

/**
 * Parse the declared server list. A name is matched exactly later, so an entry is never
 * trimmed: a blank name passes here and fails the name check instead.
 */
function parseApps(raw: unknown): Result<string[] | null> {
  if (raw === undefined || raw === null) return { ok: true, value: null };
  let detail: string | null = null;
  if (!Array.isArray(raw)) {
    detail = 'apps: expected a list of server names';
  } else {
    const bad = raw.findIndex((entry: unknown) => typeof entry !== 'string' || entry === '');
    if (bad !== -1) detail = `apps: entry ${bad} is not a non-empty string`;
  }
  if (detail !== null) return { ok: false, reason: 'apps-invalid', detail };
  return { ok: true, value: [...(raw as string[])] };
}

// ───────────────────────────────────────────────────────────────────
// 3. PARSE
// ───────────────────────────────────────────────────────────────────

/**
 * Parse BOT.md text into a definition with its defaults filled.
 *
 * @param text - The whole file.
 * @returns The definition, or a refusal such as `missing-id`, `missing-trigger`, `routine-trigger-conflict`, `skills-name-invalid`, `skills-duplicate`, `cursor-invalid`, `cursor-needs-cron` or `empty-body`, or one the routine block names itself.
 */
export function parseDefinition(text: string): Result<BotDefinition> {
  const match = FRONTMATTER.exec(text);
  if (!match) return { ok: false, reason: 'missing-frontmatter' };

  let raw: unknown;
  try {
    raw = parseYaml(match[1] ?? '');
  } catch {
    return { ok: false, reason: 'frontmatter-invalid', detail: 'not valid YAML' };
  }
  if (!isPlainObject(raw)) return { ok: false, reason: 'frontmatter-invalid', detail: 'expected a mapping' };

  const unknown = Object.keys(raw).find((key) => !FRONTMATTER_KEYS.has(key));
  if (unknown !== undefined) return { ok: false, reason: 'unknown-key', detail: unknown };

  if (raw.id === undefined || raw.id === null || raw.id === '') return { ok: false, reason: 'missing-id' };
  if (typeof raw.id !== 'string' || !BOT_ID_PATTERN.test(raw.id)) return { ok: false, reason: 'id-invalid' };

  let alias: string | null = null;
  if (raw.alias !== undefined && raw.alias !== null) {
    if (typeof raw.alias !== 'string' || raw.alias.length > ALIAS_MAX || !ALIAS_PATTERN.test(raw.alias)) {
      return { ok: false, reason: 'alias-invalid', detail: `expected lowercase letters, digits and hyphens, starting with a letter or digit, at most ${ALIAS_MAX} characters` };
    }
    alias = raw.alias;
  }

  // One source decides when a bot runs: a routine renders its own trigger, so the two keys never meet.
  let routine: Routine | null = null;
  if (raw.routine !== undefined) {
    if (raw.trigger !== undefined) {
      return { ok: false, reason: 'routine-trigger-conflict', detail: 'a routine renders its own trigger, so remove the trigger key' };
    }
    const parsedRoutine = parseRoutine(raw.routine, parseTrigger);
    if (!parsedRoutine.ok) return parsedRoutine;
    routine = parsedRoutine.value;
  }
  const trigger: Result<Trigger> = routine !== null ? { ok: true, value: renderTrigger(routine) } : parseTrigger(raw.trigger);
  if (!trigger.ok) return trigger;

  const body = (match[2] ?? '').trim();
  if (body === '') return { ok: false, reason: 'empty-body' };

  const runtime = parseRuntime(raw.runtime);
  if (!runtime.ok) return runtime;
  const budget = parseBudget(raw.budget);
  if (!budget.ok) return budget;
  const delivery = parseDelivery(raw.delivery);
  if (!delivery.ok) return delivery;
  // does: tell sends nothing, and a delivery key beside it would name a second policy.
  let resolvedDelivery = delivery.value;
  if (routine !== null) {
    const mapped = routineDelivery(routine, delivery.value, raw.delivery !== undefined);
    if (!mapped.ok) return mapped;
    resolvedDelivery = mapped.value;
  }

  if (raw.version !== undefined && !(typeof raw.version === 'string' && DOC_VERSION_PATTERN.test(raw.version))) {
    return { ok: false, reason: 'version-invalid', detail: 'expected X.Y.Z.W' };
  }
  if (raw.enabled !== undefined && typeof raw.enabled !== 'boolean') {
    return { ok: false, reason: 'enabled-invalid', detail: 'expected true or false' };
  }
  if (raw.memory !== undefined && typeof raw.memory !== 'boolean') {
    return { ok: false, reason: 'memory-invalid', detail: 'expected true or false' };
  }
  if (raw.recovery !== undefined && typeof raw.recovery !== 'boolean') {
    return { ok: false, reason: 'recovery-invalid', detail: 'expected true or false' };
  }
  if (raw.cursor !== undefined && typeof raw.cursor !== 'boolean') {
    return { ok: false, reason: 'cursor-invalid', detail: 'expected true or false' };
  }
  // A cursor marks where the last poll stopped, and only a cron fire comes back to read it.
  if (raw.cursor === true && trigger.value.kind !== 'cron') {
    return { ok: false, reason: 'cursor-needs-cron', detail: 'a cursor is handed only to a bot whose trigger is a cron start' };
  }
  if (raw.isolation !== undefined && !ISOLATION_VALUES.includes(raw.isolation as Isolation)) {
    return { ok: false, reason: 'isolation-invalid', detail: `expected one of ${ISOLATION_VALUES.join(', ')}` };
  }

  const strings: Record<string, string | null> = {};
  for (const key of ['sandbox', 'secrets', 'precheck', 'postcheck', 'spec_folder']) {
    const value = optionalString(raw, key);
    if (!value.ok) return value;
    strings[key] = value.value;
  }

  // The name becomes a file name, a keychain account and an environment key, so only the bot id grammar is safe for all three.
  if (typeof strings.secrets === 'string' && (!BOT_ID_PATTERN.test(strings.secrets) || strings.secrets.length > SECRET_NAME_MAX)) {
    return {
      ok: false,
      reason: 'secret-name-invalid',
      detail: 'expected lowercase letters, digits and hyphens, starting with a letter or digit, at most 64 characters',
    };
  }

  const apps = parseApps(raw.apps);
  if (!apps.ok) return apps;

  const stall = raw.stall_minutes;
  if (stall !== undefined && stall !== null && (typeof stall !== 'number' || !Number.isInteger(stall) || stall <= 0)) {
    return { ok: false, reason: 'stall_minutes-invalid', detail: 'expected a positive integer' };
  }
  // The watchdog judges a child by what it writes while it works. These kinds print their answer
  // only when they end and report nothing on stderr meanwhile, so a working run would read as stalled.
  if (typeof stall === 'number' && STALL_UNJUDGED_KINDS.has(runtime.value.kind)) {
    return { ok: false, reason: 'stall_minutes-unsupported', detail: `${runtime.value.kind} writes nothing until it ends, so a stall cannot be told from work` };
  }

  // The list is shape only here: whether a name resolves is the runner's and the checker's to say.
  const skills = parseSkillList(raw.skills);
  if (!skills.ok) return skills;

  return {
    ok: true,
    value: {
      id: raw.id,
      alias,
      trigger: trigger.value,
      routine,
      runtime: runtime.value,
      budget: budget.value,
      enabled: raw.enabled === undefined ? true : raw.enabled,
      memory: raw.memory ?? true,
      cursor: raw.cursor === true,
      recovery: raw.recovery === true,
      skills: skills.value,
      delivery: resolvedDelivery,
      posture: {
        isolation: (raw.isolation as Isolation | undefined) ?? null,
        sandbox: strings.sandbox ?? null,
        secrets: strings.secrets ?? null,
        apps: apps.value,
      },
      precheck: strings.precheck ?? null,
      postcheck: strings.postcheck ?? null,
      stallMinutes: typeof stall === 'number' ? stall : null,
      specFolder: strings.spec_folder ?? null,
      body,
    },
  };
}

/** Where a bot's definition lives: one `BOT.md` per bot under `bots/<id>/`. */
export function definitionPath(checkoutRoot: string, botId: string): string {
  return join(checkoutRoot, 'bots', botId, 'BOT.md');
}

/**
 * Read and parse one BOT.md file.
 *
 * @returns The definition, or a refusal; a missing file is definition-missing and other read failures are definition-unreadable.
 */
export function readDefinition(path: string): Result<BotDefinition> {
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    return {
      ok: false,
      reason: code === 'ENOENT' ? 'definition-missing' : 'definition-unreadable',
      detail: code ?? 'unknown error',
    } satisfies Refusal;
  }
  return parseDefinition(text);
}

// ───────────────────────────────────────────────────────────────────
// 4. AGENTS.MD
// ───────────────────────────────────────────────────────────────────

/** The most bytes a bot's AGENTS.md may hold, so the personality never crowds out a chat's history. */
export const AGENTS_MD_MAX_BYTES = 8_192;

/** The file name of a bot's personality and standing rules, beside its BOT.md. */
export const AGENTS_FILE = 'AGENTS.md';

/** A bot's AGENTS.md as read for a prompt: its path relative to the checkout and its trimmed text. */
export interface AgentsFile {
  path: string;
  text: string;
}

/**
 * Read a bot's optional AGENTS.md. Only a regular file counts, so the text
 * never comes from a link to somewhere outside the bot's folder. A missing
 * file and a file of only white space both read as none, so a bot without one
 * gets the prompt it always did. Nothing here writes the file.
 *
 * @returns The file, null when there is none, or `agents-md-too-large` or `agents-md-unreadable`.
 */
export function readAgentsFile(checkoutRoot: string, botId: string): Result<AgentsFile | null> {
  const relative = `bots/${botId}/${AGENTS_FILE}`;
  const path = join(checkoutRoot, 'bots', botId, AGENTS_FILE);
  let bytes: Buffer;
  try {
    if (!lstatSync(path).isFile()) return { ok: false, reason: 'agents-md-unreadable', detail: `${relative} is not a regular file` };
    bytes = readFileSync(path);
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    if (code === 'ENOENT') return { ok: true, value: null };
    return { ok: false, reason: 'agents-md-unreadable', detail: `${relative}: ${code ?? 'unknown error'}` };
  }
  if (bytes.length > AGENTS_MD_MAX_BYTES) {
    return { ok: false, reason: 'agents-md-too-large', detail: `${relative} holds ${bytes.length} bytes, over ${AGENTS_MD_MAX_BYTES}` };
  }
  const text = bytes.toString('utf8').trim();
  return { ok: true, value: text === '' ? null : { path: relative, text } };
}

// ───────────────────────────────────────────────────────────────────
// 5. ISOLATION
// ───────────────────────────────────────────────────────────────────

/**
 * Resolve the isolation a run uses: the definition's field, then the
 * repository default, else a refusal. Nothing picks a posture by itself,
 * because an unattended run has nobody to ask.
 *
 * @returns `worktree` or `shared`, or the refusal `isolation-undeclared`.
 */
export function resolveIsolation(
  definition: Pick<BotDefinition, 'posture'>,
  config: Pick<RepoConfig, 'defaultIsolation'>,
): Result<Isolation> {
  const isolation = definition.posture.isolation ?? config.defaultIsolation;
  if (isolation === null) return { ok: false, reason: 'isolation-undeclared' };
  return { ok: true, value: isolation };
}

// ───────────────────────────────────────────────────────────────────
// 6. EXECUTOR BOUNDS
// ───────────────────────────────────────────────────────────────────

/**
 * Check a parsed definition against the deep-loop executor's own bounds: a
 * known executor kind and a timeout the executor accepts. Parsing stays
 * shape-only so a runner can still read a file the executor would refuse.
 * The bounds are read from the deep-loop schema, never restated, so the
 * checker and the dispatcher cannot disagree.
 *
 * @returns Nothing on success, or `runtime-kind-unknown` or `budget.timeoutSeconds-out-of-bounds`.
 */
export function checkExecutorBounds(definition: Pick<BotDefinition, 'runtime' | 'budget'>): Result<null> {
  if (!(EXECUTOR_KINDS as readonly string[]).includes(definition.runtime.kind)) {
    return {
      ok: false,
      reason: 'runtime-kind-unknown',
      detail: `${definition.runtime.kind} is not one of ${EXECUTOR_KINDS.join(', ')}`,
    };
  }
  const timeout = executorConfigSchema.shape.timeoutSeconds.safeParse(definition.budget.timeoutSeconds);
  if (!timeout.success) {
    return {
      ok: false,
      reason: 'budget.timeoutSeconds-out-of-bounds',
      detail: timeout.error.issues.map((issue) => issue.message).join('; '),
    };
  }
  return { ok: true, value: null };
}
