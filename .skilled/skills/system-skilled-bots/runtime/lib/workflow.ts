// ───────────────────────────────────────────────────────────────────
// MODULE: Workflow File
// ───────────────────────────────────────────────────────────────────
//
// A workflow is one declared file beside the bot folders: what it is for,
// an optional event start and the steps it names. A step names a bot and the
// precheck that bot's BOT.md declares, and nothing here starts a run, so
// every start stays with the operator or a schedule. `needs` orders the
// steps and is checked here, with no runtime effect yet. A defect comes back
// as a refusal with a named reason, never a throw, and the checker prints
// each reason as `workflow.<reason>`.

import { lstatSync, readdirSync, readFileSync } from 'node:fs';
import { basename } from 'node:path';

import { parse as parseYaml } from 'yaml';

import { BOT_ID_PATTERN, parseTrigger } from './definition.js';

import type { Trigger } from './definition.js';
import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The suffix a workflow file name carries. The id is the name without it. */
export const WORKFLOW_FILE_SUFFIX = '.workflow.yaml';

/** The names the lister takes. A .yml name is listed so it is refused by name, never skipped. */
const LISTED_SUFFIXES = [WORKFLOW_FILE_SUFFIX, '.workflow.yml'];

/** The keys a workflow file may carry. */
export const WORKFLOW_KEYS = ['what', 'start', 'steps'] as const;

/** The keys one step may carry. */
export const STEP_KEYS = ['id', 'bot', 'precheck', 'needs'] as const;

/** The reasons a workflow is refused. The checker prints each as `workflow.<reason>`. */
export const WORKFLOW_REASONS = [
  'file-invalid',
  'duplicate-id',
  'step-bot-unknown',
  'step-precheck-mismatch',
  'needs-unknown',
  'needs-cycle',
  'event-source-unknown',
] as const;

/** One of the reasons a workflow is refused. */
export type WorkflowReason = (typeof WORKFLOW_REASONS)[number];

/** Seen markers past this count make the checker advise a prune. */
export const SEEN_FOLDER_ADVISORY_LIMIT = 5000;

/** The event start a workflow may declare, taken from the trigger union. */
export type EventStart = Extract<Trigger, { kind: 'event' }>;

/** One step: the bot it names, the precheck that bot declares and the steps it waits for. */
export interface WorkflowStep {
  id: string;
  bot: string;
  precheck: string | null;
  needs: string[];
}

/** A parsed workflow file. */
export interface Workflow {
  id: string;
  what: string;
  start: EventStart | null;
  steps: WorkflowStep[];
}

/** What a step reads from the bot it names: the precheck its BOT.md declares. */
export interface StepBot {
  precheck: string | null;
}

/** A cross-file defect: a step naming a bot that is missing or that declares another precheck. */
export interface WorkflowFinding {
  reason: 'step-bot-unknown' | 'step-precheck-mismatch';
  step: string;
  detail: string;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value.trim() !== '';
}

// ───────────────────────────────────────────────────────────────────
// 2. PARSE
// ───────────────────────────────────────────────────────────────────

/**
 * Read the workflow id out of a file name.
 *
 * @param fileName - The file name, with or without a directory.
 * @returns The id, or null when the name does not carry the suffix or holds nothing before it.
 */
export function workflowIdOf(fileName: string): string | null {
  if (!fileName.endsWith(WORKFLOW_FILE_SUFFIX)) return null;
  const id = fileName.slice(0, -WORKFLOW_FILE_SUFFIX.length);
  return id === '' ? null : id;
}

/**
 * Parse workflow file text into a workflow with its steps resolved. Every
 * defect comes back as a refusal with a named reason, never a throw, so a
 * checker can report every bad file instead of stopping at the first.
 *
 * @param text - The whole file.
 * @param workflowId - The id the file name carries.
 * @returns The workflow, or the first refusal in check order.
 */
export function parseWorkflow(text: string, workflowId: string): Result<Workflow> {
  if (!BOT_ID_PATTERN.test(workflowId)) {
    return {
      ok: false,
      reason: 'file-invalid',
      detail: 'the file name must be <id>.workflow.yaml with a lowercase id',
    };
  }

  let raw: unknown;
  try {
    raw = parseYaml(text);
  } catch {
    return { ok: false, reason: 'file-invalid', detail: 'not valid YAML' };
  }
  if (!isPlainObject(raw)) return { ok: false, reason: 'file-invalid', detail: 'expected a mapping' };

  const unknown = Object.keys(raw).find((key) => !(WORKFLOW_KEYS as readonly string[]).includes(key));
  if (unknown !== undefined) return { ok: false, reason: 'file-invalid', detail: `unknown key ${unknown}` };

  const what = raw.what;
  if (!nonEmptyString(what)) return { ok: false, reason: 'file-invalid', detail: 'what' };

  const rawSteps = raw.steps;
  if (!Array.isArray(rawSteps) || rawSteps.length === 0) {
    return { ok: false, reason: 'file-invalid', detail: 'steps' };
  }

  const steps: WorkflowStep[] = [];
  for (const [index, entry] of rawSteps.entries()) {
    if (!isPlainObject(entry)) return { ok: false, reason: 'file-invalid', detail: `steps[${index}]` };

    const unknownStepKey = Object.keys(entry).find((key) => !(STEP_KEYS as readonly string[]).includes(key));
    if (unknownStepKey !== undefined) {
      return { ok: false, reason: 'file-invalid', detail: `steps[${index}].${unknownStepKey}` };
    }

    const id = entry.id;
    if (typeof id !== 'string' || !BOT_ID_PATTERN.test(id)) {
      return { ok: false, reason: 'file-invalid', detail: `steps[${index}].id` };
    }

    const bot = entry.bot;
    if (typeof bot !== 'string' || !BOT_ID_PATTERN.test(bot)) {
      return { ok: false, reason: 'file-invalid', detail: `steps[${index}].bot` };
    }

    let precheck: string | null = null;
    if (entry.precheck !== undefined && entry.precheck !== null) {
      if (!nonEmptyString(entry.precheck)) {
        return { ok: false, reason: 'file-invalid', detail: `steps[${index}].precheck` };
      }
      precheck = entry.precheck.trim();
    }

    let needs: string[] = [];
    if (entry.needs !== undefined && entry.needs !== null) {
      if (!Array.isArray(entry.needs) || !entry.needs.every((name: unknown) => typeof name === 'string')) {
        return { ok: false, reason: 'file-invalid', detail: `steps[${index}].needs` };
      }
      needs = [...(entry.needs as string[])];
    }

    steps.push({ id, bot, precheck, needs });
  }

  const seen = new Set<string>();
  for (const step of steps) {
    if (seen.has(step.id)) {
      return { ok: false, reason: 'duplicate-id', detail: `step ${step.id} appears more than once` };
    }
    seen.add(step.id);
  }

  let start: EventStart | null = null;
  if (raw.start !== undefined && raw.start !== null) {
    if (!isPlainObject(raw.start) || raw.start.kind !== 'event') {
      return { ok: false, reason: 'file-invalid', detail: 'start: expected an event start' };
    }
    const parsed = parseTrigger(raw.start);
    if (!parsed.ok) {
      // An unknown event source keeps its own name, so the author reads which source is not listed.
      if (parsed.reason === 'routine-event-source-unknown') {
        return { ok: false, reason: 'event-source-unknown', detail: `start: ${parsed.detail ?? ''}` };
      }
      return { ok: false, reason: 'file-invalid', detail: `start: ${parsed.reason}` };
    }
    if (parsed.value.kind === 'event') start = parsed.value;
  }

  const ids = new Set(steps.map((step) => step.id));
  for (const step of steps) {
    for (const name of step.needs) {
      if (!ids.has(name)) {
        return {
          ok: false,
          reason: 'needs-unknown',
          detail: `step ${step.id} needs ${name}, which no step declares`,
        };
      }
    }
  }

  // A depth-first walk over the steps in file order, following needs entries in
  // order. The visiting set holds the loop being walked, so a step met twice
  // there closes a cycle and the path from its first sighting names the loop.
  const byId = new Map(steps.map((step) => [step.id, step]));
  const visiting = new Set<string>();
  const done = new Set<string>();
  const path: string[] = [];

  const walk = (id: string): string[] | null => {
    if (visiting.has(id)) return [...path.slice(path.indexOf(id)), id];
    if (done.has(id)) return null;
    visiting.add(id);
    path.push(id);
    for (const name of byId.get(id)?.needs ?? []) {
      const cycle = walk(name);
      if (cycle !== null) return cycle;
    }
    path.pop();
    visiting.delete(id);
    done.add(id);
    return null;
  };

  for (const step of steps) {
    const cycle = walk(step.id);
    if (cycle !== null) return { ok: false, reason: 'needs-cycle', detail: cycle.join(' -> ') };
  }

  return { ok: true, value: { id: workflowId, what: what.trim(), start, steps } };
}

/**
 * Read and parse one workflow file.
 *
 * @param path - The file to read.
 * @returns The workflow, or a refusal. An unreadable file is `file-invalid` with the error code.
 */
export function readWorkflow(path: string): Result<Workflow> {
  let text: string;
  try {
    // A link could point anywhere, so only a plain file is read.
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) return { ok: false, reason: 'file-invalid', detail: 'symlink' };
    // A FIFO or device blocks the read, so only a regular file is read.
    if (!stat.isFile()) return { ok: false, reason: 'file-invalid', detail: 'not a regular file' };
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    return { ok: false, reason: 'file-invalid', detail: code ?? 'unreadable' };
  }
  const id = workflowIdOf(basename(path));
  if (id === null) {
    return { ok: false, reason: 'file-invalid', detail: `expected a name ending in ${WORKFLOW_FILE_SUFFIX}` };
  }
  return parseWorkflow(text, id);
}

/**
 * List the workflow files directly in a bots folder, every entry but a folder, so a link or a .yml name is refused rather than skipped.
 *
 * @param botsDir - The folder holding the bot folders and the workflow files.
 * @returns The file names, sorted. A missing or unreadable folder gives an empty list.
 */
export function listWorkflowFiles(botsDir: string): string[] {
  try {
    return readdirSync(botsDir, { withFileTypes: true })
      .filter((entry) => !entry.isDirectory() && LISTED_SUFFIXES.some((suffix) => entry.name.endsWith(suffix)))
      .map((entry) => entry.name)
      .sort();
  } catch {
    return [];
  }
}

// ───────────────────────────────────────────────────────────────────
// 3. STEPS
// ───────────────────────────────────────────────────────────────────

function shown(value: string | null): string {
  return value === null ? 'none' : `"${value}"`;
}

/**
 * Check every step against the bots the checker parsed. This is the
 * cross-file check, which the checker runs with every bot it parsed: a step
 * names a bot and the precheck that bot's BOT.md declares, so a missing bot
 * or a precheck that differs is a finding. It reads nothing from disk.
 *
 * @param workflow - The parsed workflow whose steps are checked.
 * @param bots - Every parsed bot, keyed by id.
 * @returns One finding per step that does not match, in step order. Empty when every step matches.
 */
export function checkWorkflowSteps(workflow: Workflow, bots: ReadonlyMap<string, StepBot>): WorkflowFinding[] {
  const findings: WorkflowFinding[] = [];
  for (const step of workflow.steps) {
    const bot = bots.get(step.bot);
    if (bot === undefined) {
      findings.push({
        reason: 'step-bot-unknown',
        step: step.id,
        detail: `step ${step.id} names bot ${step.bot}, which has no parsed bots/${step.bot}/BOT.md`,
      });
      continue;
    }
    const botPrecheck = bot.precheck;
    if (botPrecheck !== step.precheck) {
      findings.push({
        reason: 'step-precheck-mismatch',
        step: step.id,
        detail: `step ${step.id} names precheck ${shown(step.precheck)} but bots/${step.bot}/BOT.md declares ${shown(botPrecheck)}`,
      });
    }
  }
  return findings;
}
