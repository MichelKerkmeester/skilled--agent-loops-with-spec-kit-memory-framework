// ───────────────────────────────────────────────────────────────────
// MODULE: Import Closure Tests
// ───────────────────────────────────────────────────────────────────
//
// A verb that only reads a state root loads the context, the repository
// config and the installer, and never the runner. The modules those verbs
// reach are walked here, and each verb is run against a temp world so the
// light load is shown to answer the document and the exit a full load
// answers.

import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { BOTS_CLI, botWorld, IDENTITY, writeBot } from './runner-support.js';
import { writeRecord, writeStatusItem } from './status-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const LIB = resolve(import.meta.dirname, '..', 'lib');
const INTERCEPT = resolve(import.meta.dirname, 'fixtures', 'launchctl-intercept.cjs');
const MODULE_LOG_HOOK = resolve(import.meta.dirname, 'fixtures', 'module-log-register.mjs');

/** The modules a light verb must never reach. */
const HEAVY = ['runner.ts', 'request-drain.ts', 'answer.ts', 'channel-whatsapp.ts'];

/** The entry modules the light verbs load. */
const LIGHT_ENTRIES = ['status.ts', 'installer.ts', 'event-intake.ts', 'run-context.ts', 'run-history.ts', 'needs-you.ts', 'request-queue.ts'];

/** The modules a kept-alive listener loads, none of which may reach the runner. */
const LISTENER_ENTRIES = ['answer.ts', 'channel-telegram.ts', 'channel-slack.ts', 'channel-whatsapp.ts', 'channel-signal.ts', 'event-intake.ts', 'request-queue.ts', 'dispatch.ts', 'actor.ts'];

/**
 * The `./x.js` specifiers one lib module imports or re-exports as values.
 *
 * A type-only statement is erased before the module graph is built, so it is
 * no edge. A dynamic import is a call the module makes when it runs, not an
 * edge it holds when it loads, so it is no edge either.
 */
function valueEdgesOf(file: string): string[] {
  const code = readFileSync(file, 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
  const statement = /^[ \t]*(import|export)\s+(type\s+)?[^;]*?from\s+['"]\.\/([^'"]+)['"]/gm;
  const edges: string[] = [];
  for (const match of code.matchAll(statement)) {
    if (match[2] !== undefined) continue;
    edges.push(match[3]);
  }
  return edges;
}

/** Every lib module a value import from `entry` reaches, the entry included. */
function closureOf(entry: string): string[] {
  const seen = new Set<string>();
  const pending = [entry];
  while (pending.length > 0) {
    const name = pending.pop() as string;
    if (seen.has(name)) continue;
    seen.add(name);
    for (const specifier of valueEdgesOf(join(LIB, name))) pending.push(`${specifier.replace(/\.js$/, '')}.ts`);
  }
  return [...seen].sort();
}

/** Run one light verb through the real CLI, with launchctl intercepted and the account home in a temp folder. */
function runVerb(world: BotWorld, verb: string): { status: number | null; stdout: string; stderr: string } {
  const run = spawnSync(process.execPath, ['--require', INTERCEPT, BOTS_CLI, verb, '--json', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
    cwd: world.checkoutRoot,
    encoding: 'utf8',
    timeout: 60_000,
    env: {
      ...world.env,
      BOTS_TEST_LAUNCHCTL_LOG: join(tempDir('bots-launchctl-log-'), 'calls.jsonl'),
      BOTS_TEST_ACCOUNT_HOME: world.home,
    },
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/** Run one verb through the real CLI with a module log, and read back the runtime modules it loaded. */
function loadedModules(world: BotWorld, args: string[]): { status: number | null; stderr: string; modules: string[] } {
  const log = join(tempDir('bots-module-log-'), 'modules.txt');
  const run = spawnSync(process.execPath, ['--disable-warning=DEP0205', '--import', MODULE_LOG_HOOK, '--require', INTERCEPT, BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
    cwd: world.checkoutRoot,
    encoding: 'utf8',
    timeout: 60_000,
    input: '',
    env: {
      ...world.env,
      BOTS_TEST_LAUNCHCTL_LOG: join(tempDir('bots-launchctl-log-'), 'calls.jsonl'),
      BOTS_TEST_ACCOUNT_HOME: world.home,
      BOTS_TEST_MODULE_LOG: log,
    },
  });
  // A verb that resolved no file module writes no log, which reads the same as an empty one.
  const urls = existsSync(log) ? readFileSync(log, 'utf8').split('\n') : [];
  const modules = urls.filter((url) => url.includes('/runtime/lib/') && url.endsWith('.ts')).map((url) => basename(url));
  return { status: run.status, stderr: run.stderr, modules: [...new Set(modules)].sort() };
}

/** The document one verb prints, with its exit and its stderr checked first. */
function documentOf(world: BotWorld, verb: string): Record<string, unknown> {
  const run = runVerb(world, verb);
  expect(run.status, `${verb} exit`).toBe(0);
  expect(run.stderr, `${verb} stderr`).toBe('');
  return JSON.parse(run.stdout) as Record<string, unknown>;
}

/** A bot whose routine the routines verb has a row to build. */
function writeRoutineBot(world: BotWorld): void {
  writeBot(
    world,
    'digest',
    [
      '---',
      'id: digest',
      'routine:',
      '  what: the morning digest',
      '  starts:',
      '    - {kind: cron, expression: "15 */6 * * *"}',
      '  does: tell',
      '  until: the digest is sent',
      'runtime: {kind: cli-codex}',
      'isolation: shared',
      '---',
      'Summarize the commits.',
      '',
    ].join('\n'),
  );
}

describe('PF-03 light verbs load no runner', () => {
  it.each(LIGHT_ENTRIES)('reaches no runner module from %s', (entry) => {
    expect(closureOf(entry).filter((name) => HEAVY.includes(name))).toEqual([]);
  });

  it('answers an empty world with the document and the exit a full load answers', () => {
    const world = botWorld();
    expect(documentOf(world, 'status')).toMatchObject({
      version: 1,
      stale: false,
      staleIdentities: [],
      rows: [],
      duplicateRoots: [],
      notes: [],
      listeners: [],
      quarantined: [],
    });
    expect(documentOf(world, 'activity')).toEqual({ version: 1, groups: [] });
    expect(documentOf(world, 'runs')).toEqual({ version: 1, runs: [], skipped: [] });
    expect(documentOf(world, 'routines')).toEqual({ version: 1, routines: [] });
    expect(documentOf(world, 'inbox')).toEqual({ version: 1, items: [] });
  });

  it('answers a world with one run, one item and one routine with the document and the exit a full load answers', () => {
    const world = botWorld();
    writeRoutineBot(world);
    writeRecord(world.stateRoot, {
      identity: IDENTITY,
      botId: 'manual-ok',
      runId: 'run-1',
      dispatchedAt: '2026-11-20T09:00:00.000Z',
      repositoryPath: world.checkoutRoot,
    });
    writeStatusItem(world.stateRoot, {
      identity: IDENTITY,
      botId: 'manual-ok',
      id: 'item-1',
      createdAt: '2026-11-20T09:00:00.000Z',
      expiresAt: '2099-01-01T00:00:00.000Z',
    });

    expect(documentOf(world, 'runs')).toEqual({
      version: 1,
      runs: [
        {
          identity: IDENTITY,
          botId: 'manual-ok',
          runId: 'run-1',
          dispatchedAt: '2026-11-20T09:00:00.000Z',
          exitReason: 'converged',
          exitClass: null,
          durationMinutes: 0.1,
          costUsd: null,
        },
      ],
      skipped: [],
    });

    expect(documentOf(world, 'inbox')).toEqual({
      version: 1,
      items: [
        {
          id: 'item-1',
          botId: 'manual-ok',
          kind: null,
          question: 'SECRET-QUESTION-TEXT: merge or open a PR?',
          state: 'open',
          at: '2026-11-20T09:00:00.000Z',
          options: ['merge', 'open a PR'],
          createdAt: '2026-11-20T09:00:00.000Z',
          expiresAt: '2099-01-01T00:00:00.000Z',
          answer: null,
          grants: null,
        },
      ],
    });

    const routines = documentOf(world, 'routines');
    expect(routines.version).toBe(1);
    const rows = routines.routines as Record<string, unknown>[];
    expect(rows).toHaveLength(1);
    expect(rows[0]).toMatchObject({
      botId: 'digest',
      what: 'the morning digest',
      does: 'tell',
      until: 'the digest is sent',
      untilMetAt: null,
      failureStreak: 0,
      lastRun: null,
      lastFire: null,
      missed: null,
    });
    expect(rows[0].starts).toEqual([{ kind: 'cron', expression: '15 */6 * * *', summary: 'every 6h' }]);
    // No install record, so the routine has no next fire rather than a guess.
    expect(rows[0].nextFireAt).toBeNull();

    const status = documentOf(world, 'status');
    expect(status.version).toBe(1);
    expect(status.stale).toBe(false);
    expect(status.quarantined).toEqual([]);
    expect(status.notes).toEqual([]);
  });
});

describe('PF-04 listener modules load no runner', () => {
  it.each(LISTENER_ENTRIES)('reaches no runner module from %s', (entry) => {
    expect(closureOf(entry)).not.toContain('runner.ts');
  });
});

describe('PF-03 a read verb started from bots.cjs loads no runner', () => {
  it.each(['status', 'activity', 'runs', 'routines', 'inbox'])('%s --json loads no runner', (verb) => {
    const run = loadedModules(botWorld(), [verb, '--json']);
    expect(run.status, `${verb} exit`).toBe(0);
    // The context module is the proof the log sees what a light load reaches.
    expect(run.modules).toContain('run-context.ts');
    expect(run.modules.filter((name) => HEAVY.includes(name))).toEqual([]);
  });
});

describe('PF-08 an empty drain started from bots.cjs loads no runner', () => {
  it('drain loads the queue and no runner', () => {
    const run = loadedModules(botWorld(), ['drain']);
    expect(run.status, 'drain exit').toBe(0);
    expect(run.modules).toContain('request-queue.ts');
    expect(run.modules.filter((name) => HEAVY.includes(name))).toEqual([]);
  });
});

describe('PF-04 a listener started from bots.cjs loads no runner', () => {
  it.each([['channel', 'listen', 'telegram'], ['channel', 'listen', 'slack'], ['intake', 'listen', 'clickup']])('%s %s %s loads no runner', (verb, sub, name) => {
    const run = loadedModules(botWorld(), [verb, sub, name]);
    // The world stores no secret, so each listener refuses before it binds a port.
    expect(run.status, `${verb} ${sub} ${name} exit`).toBe(4);
    expect(run.stderr).toContain('secret-unknown');
    expect(run.modules).toContain('run-context.ts');
    expect(run.modules).not.toContain('runner.ts');
  });
});
