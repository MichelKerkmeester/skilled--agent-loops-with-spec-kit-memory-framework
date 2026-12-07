// ───────────────────────────────────────────────────────────────────
// MODULE: First-Run Setup Tests
// ───────────────────────────────────────────────────────────────────
//
// Every case runs in a temp state root and a temp checkout with fake io, a
// fake host and a fake job installer, so no test runs brew, cargo, launchctl
// or a hook installer, reaches the network or writes the real state root.
// The answer rule is the CLI's own confirmChange rather than a copy of it, so
// a case proves the yes setup waits for is the shipped one.

import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { readDefinition } from '../lib/definition.js';
import {
  CARGO_NO,
  CARGO_NONE,
  CHANNEL_NO,
  CONFIG_FILE,
  DRAIN_HELD,
  FONT_INSTALL,
  FONT_NO,
  FONT_NONE,
  checkFirstRun,
  checkoutFile,
  configTreeFor,
  firstRunIdentity,
  firstRunSteps,
  firstRunSettled,
  gitHookBots,
  listBotIds,
  planFirstRun,
  proposedIdentity,
  removeFirstRun,
  SCREEN_NO,
  screenLater,
  setupFirstRun,
  sha256,
} from '../lib/first-run-setup.js';
import { defaultSeams } from '../lib/installer.js';
import { parseRepoConfig } from '../lib/repo-config.js';
import { FIRST_RUN_SCOPE, readSetupRecord, updateSetupScope } from '../lib/setup-steps.js';
import { identityStatePaths, setupFile } from '../lib/state-root.js';
import { BOTS_CLI } from './runner-support.js';
import { cleanupTemp, isolatedEnv, tempDir, tempRepo, writeConfig } from './support.js';

import type { ChannelSeams, CheckerSeam, FirstRunOptions } from '../lib/first-run-setup.js';

// ───────────────────────────────────────────────────────────────────
// 1. THE CLI UNDER TEST
// ───────────────────────────────────────────────────────────────────

/** A stream the answer rule prints on, kept so a case reads no terminal. */
interface Renderer {
  write(text: string): void;
}

/** The CLI's own answer rule, so a case proves the yes a setup run waits for is the shipped one. */
interface Cli {
  confirmChange(commands: string[], io: { stdout: Renderer; stderr: Renderer; readLine(): string }): boolean;
}

const { confirmChange } = createRequire(import.meta.url)(BOTS_CLI) as Cli;

// ───────────────────────────────────────────────────────────────────
// 2. THE WORLD
// ───────────────────────────────────────────────────────────────────

/**
 * Everything one first-run case reads and records: what the terminal was
 * asked, what the host was told and which jobs the installer holds.
 *
 * Every fake answers "no" to anything a case did not script, so a step a later
 * brief appends cannot pass by accident on a world that never heard of it.
 */
interface World {
  options: FirstRunOptions;
  lines: string[];
  confirms: string[][];
  asks: string[];
  runs: string[][];
  interactive: string[][];
  jobCalls: string[];
  installed: Set<string>;
}

/**
 * A first-run world over fakes only: a temp state root, a scripted terminal, a
 * recording host and a recording job installer, so a case drives the real step
 * table without prompting, installing or reaching a network.
 *
 * The identity comes from the checkout itself, so a case proves the config
 * setup writes is the one this repository resolves rather than one a test
 * planted.
 */
function world(input: {
  checkoutRoot: string;
  stateRoot?: string;
  answers?: string[];
  replies?: string[];
  skilledTree?: string;
  configTree?: string | null;
  checker?: CheckerSeam;
  pathDirs?: string[];
  fonts?: FirstRunOptions['fonts'];
}): World {
  const stateRoot = input.stateRoot ?? tempDir('bots-state-');
  const resolved = firstRunIdentity({ checkoutRoot: input.checkoutRoot, env: isolatedEnv() });
  if (!resolved.ok) throw new Error(resolved.reason);

  const answers = [...(input.answers ?? [])];
  const replies = [...(input.replies ?? [])];
  const sink: Renderer = { write: () => true };

  const options: FirstRunOptions = {
    stateRoot,
    identity: resolved.value.identity,
    writeIdentity: resolved.value.write,
    checkoutRoot: input.checkoutRoot,
    skilledTree: input.skilledTree ?? tempDir('bots-tree-'),
    // A null configTree is a case's own answer, so only an absent one falls back to the checkout.
    configTree: input.configTree !== undefined ? input.configTree : configTreeFor(input.checkoutRoot),
    actor: 'tester',
    io: {
      out: (line) => {
        world.lines.push(line);
      },
      confirm: async (commands) => {
        world.confirms.push(commands);
        const answer = answers.shift() ?? 'no';
        return confirmChange(commands, { stdout: sink, stderr: sink, readLine: () => answer });
      },
      ask: async (question) => {
        world.asks.push(question);
        return replies.shift() ?? '';
      },
      promptSecret: async () => null,
      runInteractive: (argv) => {
        world.interactive.push(argv);
        return 0;
      },
    },
    host: {
      env: { PATH: (input.pathDirs ?? [tempDir('bots-bin-')]).join(':'), HOME: tempDir('bots-home-') },
      run: (argv) => {
        world.runs.push(argv);
        return { status: 0, stdout: '', stderr: '' };
      },
      now: () => new Date('2026-12-01T10:00:00Z'),
      sleep: async () => {},
      randomHex: (bytes) => '0'.repeat(bytes * 2),
      fetch: async () => {
        throw new Error('no network in tests');
      },
    },
    jobs: {
      installed: (id) => world.installed.has(id),
      install: (id) => {
        world.jobCalls.push(`install ${id}`);
        return { ok: true, value: null };
      },
      enable: (id) => {
        world.jobCalls.push(`enable ${id}`);
        world.installed.add(id);
        return { ok: true, value: null };
      },
      uninstall: (id) => {
        world.jobCalls.push(`uninstall ${id}`);
        world.installed.delete(id);
        return { ok: true, value: null };
      },
    },
    checker: input.checker ?? (() => ({ exitCode: 0, lines: ['PASS: fake: checked'] })),
    // The font row reads the host's platform and font folders, so a world pins a host off macOS,
    // where the row is settled and asks nothing, unless a case hands in its own.
    fonts: input.fonts ?? { platform: 'linux', folders: [] },
  };

  const world: World = {
    options,
    lines: [],
    confirms: [],
    asks: [],
    runs: [],
    interactive: [],
    jobCalls: [],
    installed: new Set<string>(),
  };

  return world;
}

/** The config as it reads on disk, so a case compares the bytes setup wrote rather than a summary of them. */
function readConfigText(checkoutRoot: string): string {
  return readFileSync(join(checkoutRoot, 'bots', 'config.json'), 'utf8');
}

afterEach(cleanupTemp);

describe('FS-03 config is shown and written only after yes', () => {
  it('a fresh repo with no remote gets a config the parser accepts', async () => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    await setupFirstRun(run.options);

    const text = readConfigText(checkout);
    const parsed = parseRepoConfig(JSON.parse(text));
    expect(parsed.ok).toBe(true);
    if (!parsed.ok) return;
    expect(parsed.value.defaultIsolation).toBe('worktree');
    expect(parsed.value.identity).toBe(proposedIdentity(checkout));
    expect(Object.keys(JSON.parse(text) as Record<string, unknown>)).not.toContain('skilledTree');

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const entry = record.value.scopes[FIRST_RUN_SCOPE]?.steps.config;
    expect(entry?.by).toBe('setup');
    expect(entry?.files).toEqual([{ path: CONFIG_FILE, sha256: sha256(text) }]);

    expect(run.lines).toContain(`bots: ${CONFIG_FILE} will read:`);
  });

  it('two remote-less repos with the same folder name get different identities', () => {
    const a = join(tempDir('bots-a-'), 'app');
    const b = join(tempDir('bots-b-'), 'app');
    for (const dir of [a, b]) {
      mkdirSync(dir);
      execFileSync('git', ['-C', dir, 'init', '-q']);
    }

    expect(proposedIdentity(a)).not.toBe(proposedIdentity(b));
    for (const dir of [a, b]) expect(proposedIdentity(dir)).toMatch(/^local\/app-[0-9a-f]{8}$/);
    expect(firstRunIdentity({ checkoutRoot: a, env: isolatedEnv() })).toEqual({
      ok: true,
      value: { identity: proposedIdentity(a), write: true },
    });
  });

  it('a repo whose origin resolves gets no identity key', async () => {
    const checkout = tempRepo('https://github.com/acme/widget.git');
    expect(firstRunIdentity({ checkoutRoot: checkout, env: isolatedEnv() })).toEqual({
      ok: true,
      value: { identity: 'acme/widget', write: false },
    });

    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    await setupFirstRun(run.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(Object.keys(config)).not.toContain('identity');
    expect(config.defaultIsolation).toBe('worktree');
  });

  it('an existing key is kept and reported', async () => {
    const checkout = tempRepo();
    writeConfig(checkout, { defaultIsolation: 'shared' });
    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    await setupFirstRun(run.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(config.defaultIsolation).toBe('shared');
    expect(config.identity).toBe(proposedIdentity(checkout));
    expect(run.lines).toContain('bots: kept defaultIsolation as "shared"');

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps.config?.files?.[0]?.keys).toEqual(['identity']);
  });

  it('a linked worktree gains skilledTree', async () => {
    const main = tempDir('bots-main-');
    const checkout = tempDir('bots-wt-');
    writeFileSync(join(checkout, '.git'), `gitdir: ${join(main, '.git', 'worktrees', 'wt')}\n`);
    expect(configTreeFor(checkout)).toBe(main);

    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    await setupFirstRun(run.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(config.skilledTree).toBe(main);
  });

  it.each(['no', '', 'y', 'YES'])('the answer %j writes no config', async (answer) => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: [answer] });

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'config' });
    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(false);
  });

  it('a worktree of a bare repository names no tree', () => {
    const root = tempDir('bots-bare-');
    const bare = join(root, 'wt');
    mkdirSync(bare);
    writeFileSync(join(bare, '.git'), `gitdir: ${join(root, 'repo.git', 'worktrees', 'wt')}\n`);
    expect(configTreeFor(bare)).toBeNull();

    const linked = join(root, 'wt2');
    mkdirSync(linked);
    writeFileSync(join(linked, '.git'), `gitdir: ${join(root, 'main', '.git', 'worktrees', 'wt2')}\n`);
    expect(configTreeFor(linked)).toBe(join(root, 'main'));
  });

  it('a proposal the config reader would refuse fails before the question', async () => {
    const checkout = tempRepo();
    // The world resolves its identity from the config, so the bad value lands after it is built.
    const run = world({ checkoutRoot: checkout, answers: ['yes'] });
    // The proposal keeps a key the file already holds, so a value the reader refuses must stop the step before the yes.
    expect(parseRepoConfig({ defaultIsolation: 'bogus' }).ok).toBe(false);
    writeConfig(checkout, { defaultIsolation: 'bogus' });

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'config' });
    expect(run.confirms).not.toContainEqual([`write ${CONFIG_FILE}`]);
  });

  it('a folder name with nothing usable falls back to repo', () => {
    const dir = join(tempDir('bots-dots-'), '...');
    mkdirSync(dir);

    expect(proposedIdentity(dir)).toMatch(/^local\/repo-[0-9a-f]{8}$/);
  });
});

describe('FS-03 modes keep the state owner-only', () => {
  it('state folders are 0700 and setup.json is 0600', async () => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    await setupFirstRun(run.options);

    const paths = identityStatePaths(run.options.stateRoot, run.options.identity);
    for (const folder of [paths.base, paths.records, paths.secrets, paths.installs, paths.requests.inbox]) {
      expect(statSync(folder).mode & 0o777, folder).toBe(0o700);
    }
    expect(statSync(setupFile(run.options.stateRoot, run.options.identity)).mode & 0o777).toBe(0o600);
  });
});

describe('FS-03 resume writes nothing twice', () => {
  it('a rerun after the config step leaves the config alone', async () => {
    const checkout = tempRepo();
    const first = world({ checkoutRoot: checkout, answers: ['yes'] });
    await setupFirstRun(first.options);

    const config = join(checkout, 'bots', 'config.json');
    const text1 = readConfigText(checkout);
    const mtime1 = statSync(config).mtimeMs;

    const second = world({ checkoutRoot: checkout, stateRoot: first.options.stateRoot });
    await setupFirstRun(second.options);

    expect(second.confirms.filter((commands) => commands.includes(`write ${CONFIG_FILE}`))).toEqual([]);
    expect(readConfigText(checkout)).toBe(text1);
    expect(statSync(config).mtimeMs).toBe(mtime1);

    const record = readSetupRecord(second.options.stateRoot, second.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps.config?.by).toBe('setup');
  });
});

describe('FS-04 a first bot from a recipe, then the checker', () => {
  it('with no bot the default recipe lands and the real checker passes it', async () => {
    const checkout = tempRepo();
    // The real checker only reads, so it runs here over the temp checkout.
    const run = world({
      checkoutRoot: checkout,
      answers: ['yes', 'yes'],
      checker: (root) => defaultSeams().checker(root, isolatedEnv()),
    });

    await setupFirstRun(run.options);

    const bot = join(checkout, 'bots', 'nightly-report', 'BOT.md');
    expect(existsSync(bot)).toBe(true);
    const text = readFileSync(bot, 'utf8');
    expect(text).toContain('id: nightly-report');
    expect(run.asks).toContain('Recipe [nightly-report]: ');
    expect(run.confirms).toContainEqual(['write bots/nightly-report/BOT.md']);
    expect(run.lines).toContain('bots: setup will write bots/nightly-report/BOT.md');

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const steps = record.value.scopes[FIRST_RUN_SCOPE]?.steps;
    expect(steps?.bot?.by).toBe('setup');
    expect(steps?.bot?.files).toEqual([{ path: 'bots/nightly-report/BOT.md', sha256: sha256(text) }]);
    expect(steps?.checker?.state).toBe('done');
  }, 60_000);

  it('a repo with a bot reads done by found and writes nothing', async () => {
    const checkout = tempRepo();
    mkdirSync(join(checkout, 'bots', 'existing'), { recursive: true });
    writeFileSync(join(checkout, 'bots', 'existing', 'BOT.md'), 'id: existing\n');

    const checked = await checkFirstRun(world({ checkoutRoot: checkout }).options);
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'bot')).toMatchObject({ state: 'done', by: 'found' });

    const run = world({ checkoutRoot: checkout, answers: ['yes'] });
    await setupFirstRun(run.options);

    const writes = run.confirms.filter((commands) =>
      commands.some((command) => command.startsWith('write bots/') && command.endsWith('BOT.md')),
    );
    expect(writes).toEqual([]);
    expect(listBotIds(checkout)).toEqual(['existing']);
  });

  it.each(['no', '', 'y'])('the answer %j writes no bot', async (answer) => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes', answer] });

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'bot' });
    expect(listBotIds(checkout)).toEqual([]);
  });

  it('a failed check prints its FAIL lines as written and stops before any job', async () => {
    const checkout = tempRepo();
    const failure = 'FAIL: definition.missing-trigger: bots/nightly-report/BOT.md has no trigger';
    const run = world({
      checkoutRoot: checkout,
      answers: ['yes', 'yes'],
      checker: () => ({ exitCode: 1, lines: ['PASS: config: ok', failure] }),
    });

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'checker' });
    expect(run.lines).toContain(failure);
    expect(run.lines).not.toContain('PASS: config: ok');
    expect(run.jobCalls).toEqual([]);
  });

  it('with no gallery the template lands under the asked id', async () => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes', 'yes'], replies: ['my-bot'] });
    run.options.recipesDir = tempDir('bots-recipes-');

    await setupFirstRun(run.options);

    const bot = join(checkout, 'bots', 'my-bot', 'BOT.md');
    expect(existsSync(bot)).toBe(true);
    const text = readFileSync(bot, 'utf8');
    expect(text).toContain('id: my-bot');
    expect(text).not.toContain('<your-bot-id>');
  });

  it('a bot that appears between the check and the write is refused, not overwritten', async () => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes', 'yes'] });
    const bot = join(checkout, 'bots', 'nightly-report', 'BOT.md');
    const confirm = run.options.io.confirm;
    // The plant lands at the yes, so the file is there after the check and before the write.
    run.options.io.confirm = async (commands) => {
      if (commands.length === 1 && commands[0] === 'write bots/nightly-report/BOT.md') {
        mkdirSync(dirname(bot), { recursive: true });
        writeFileSync(bot, 'planted\n');
      }
      return confirm(commands);
    };

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({
      kind: 'failed',
      step: 'bot',
      detail: 'bot-exists: bots/nightly-report/BOT.md',
    });
    expect(readFileSync(bot, 'utf8')).toBe('planted\n');
  });

  it('a bot folder that is a link is refused', async () => {
    const checkout = tempRepo('https://github.com/acme/widget.git');
    writeConfig(checkout, { defaultIsolation: 'worktree' });
    const outside = tempDir('bots-outside-');
    mkdirSync(join(checkout, 'bots'), { recursive: true });
    symlinkSync(outside, join(checkout, 'bots', 'nightly-report'));

    const run = world({ checkoutRoot: checkout, answers: ['yes'] });
    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'bot' });
    expect(outcome.kind === 'failed' ? outcome.detail : null).toMatch(/^bot-path-outside/);
    expect(existsSync(join(outside, 'BOT.md'))).toBe(false);
  });

  it('the template path refuses a bot id the pattern rejects', async () => {
    const checkout = tempRepo();
    const run = world({ checkoutRoot: checkout, answers: ['yes'], replies: ['Bad Id'] });
    run.options.recipesDir = tempDir('bots-recipes-');

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toEqual({ kind: 'failed', step: 'bot', detail: 'bot-id-invalid: Bad Id' });
    expect(existsSync(join(checkout, 'bots', 'Bad Id'))).toBe(false);
  });

  it('a full run ends by naming the next commands and runs no bot', async () => {
    const { w } = await fullSetup();

    const done = w.lines.indexOf('bots: setup done; next:');
    const runLine = w.lines.indexOf('  bots run nightly-report');
    const statusLine = w.lines.indexOf('  bots status');

    expect(done).toBeGreaterThanOrEqual(0);
    expect(runLine).toBeGreaterThan(done);
    expect(statusLine).toBeGreaterThan(runLine);
    expect(w.runs).toEqual([]);
    expect(w.interactive).toEqual([]);
  });
});

/**
 * A checkout that already has its config and one bot, so the first question a
 * run asks is the drain job's.
 *
 * The bot text is the definition the parser reads, so a case that needs a
 * git-hook bot proves the offer is made for a definition the parser accepts
 * rather than one it silently drops.
 *
 * @param trigger - The trigger block the one bot declares, as YAML flow text.
 * @returns The checkout root.
 */
function readyRepo(trigger: string): string {
  const checkout = tempRepo('https://github.com/acme/widget.git');
  writeConfig(checkout, { defaultIsolation: 'worktree' });
  mkdirSync(join(checkout, 'bots', 'one'), { recursive: true });
  writeFileSync(
    join(checkout, 'bots', 'one', 'BOT.md'),
    [
      '---',
      'id: one',
      `trigger: ${trigger}`,
      'runtime: {kind: cli-codex}',
      'isolation: shared',
      'delivery: local-only',
      'version: 1.0.0.0',
      '---',
      'Write a short note.',
      '',
    ].join('\n'),
  );
  return checkout;
}

/** A Skilled tree that ships the screen's crate, so a build has a manifest to read. */
function crateTree(): string {
  const tree = tempDir('bots-tree-');
  mkdirSync(join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
  writeFileSync(join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'Cargo.toml'), '[package]\nname = "bots-tui"\n');
  return tree;
}

/**
 * A PATH folder holding the named commands as executable stubs, so a lookup
 * finds them and nothing ever runs.
 *
 * @param names - The command names to place in the folder.
 * @returns The folder to hand in as a PATH entry.
 */
function binWith(...names: string[]): string {
  const bin = tempDir('bots-bin-');
  for (const name of names) writeFileSync(join(bin, name), '#!/bin/sh\nexit 0\n', { mode: 0o755 });
  return bin;
}

describe('FS-05 the drain job is installed and enabled after one yes', () => {
  it('a yes sends install then enable to the job fake', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['yes'] });

    await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual(['install drain', 'enable drain']);
    expect(run.confirms).toContainEqual(['bots schedule install drain', 'bots enable drain']);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['job:drain']?.undo).toEqual({ kind: 'job', id: 'drain' });
  });

  it('a no sends nothing', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['no'] });

    const outcome = await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual([]);
    expect(outcome).toMatchObject({ kind: 'waiting', step: 'job:drain' });
  });

  it('no bot run starts and no bot schedule is enabled', async () => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes', 'yes', 'yes'],
      replies: ['no', 'no', 'no', 'no'],
    });

    await setupFirstRun(run.options);

    expect(run.jobCalls.every((call) => call.endsWith(' drain'))).toBe(true);
    expect(run.runs).toEqual([]);
    expect(run.interactive.filter((argv) => argv.includes('run'))).toEqual([]);
  });

  it('a refused install stops before enable', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['yes'] });
    run.options.jobs = {
      ...run.options.jobs,
      install: (id) => {
        run.jobCalls.push(`install ${id}`);
        return { ok: false, reason: 'job-refused', detail: 'test' };
      },
    };

    const outcome = await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual(['install drain']);
    expect(outcome).toMatchObject({ kind: 'failed', step: 'job:drain' });
  });

  it('a refused enable takes the install back', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['yes'] });
    run.options.jobs = {
      ...run.options.jobs,
      enable: (id) => {
        run.jobCalls.push(`enable ${id}`);
        return { ok: false, reason: 'job-refused', detail: 'test' };
      },
    };

    const outcome = await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual(['install drain', 'enable drain', 'uninstall drain']);
    expect(outcome).toMatchObject({ kind: 'failed', step: 'job:drain' });

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['job:drain']?.undo).toBeNull();
  });

  it('a run killed between install and enable is finished by the rerun, and remove uninstalls the job', async () => {
    const checkout = readyRepo('{kind: manual}');
    const first = world({ checkoutRoot: checkout, answers: ['yes'] });
    first.options.jobs = {
      ...first.options.jobs,
      enable: (id) => {
        first.jobCalls.push(`enable ${id}`);
        throw new Error('killed');
      },
    };

    await expect(setupFirstRun(first.options)).rejects.toThrow('killed');

    const record = readSetupRecord(first.options.stateRoot, first.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['job:drain']).toMatchObject({
      state: 'missing',
      by: 'setup',
      detail: DRAIN_HELD,
      undo: { kind: 'job', id: 'drain' },
    });

    const rerun = world({
      checkoutRoot: checkout,
      stateRoot: first.options.stateRoot,
      answers: ['yes'],
      replies: ['no', 'no', 'no', 'no'],
    });
    rerun.options.jobs = { ...rerun.options.jobs, present: (id) => id === 'drain' };

    const checked = await checkFirstRun(rerun.options);
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'job:drain')).toMatchObject({
      state: 'missing',
      by: 'setup',
      detail: DRAIN_HELD,
      commands: ['bots enable drain'],
    });

    await setupFirstRun(rerun.options);

    expect(rerun.jobCalls).toEqual(['enable drain']);
    expect(rerun.confirms).toContainEqual(['bots enable drain']);

    const after = readSetupRecord(rerun.options.stateRoot, rerun.options.identity);
    expect(after.ok).toBe(true);
    if (!after.ok) return;
    expect(after.value.scopes[FIRST_RUN_SCOPE]?.steps['job:drain']).toMatchObject({
      state: 'done',
      by: 'setup',
      undo: { kind: 'job', id: 'drain' },
    });

    const remove = world({ checkoutRoot: checkout, stateRoot: first.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(remove.jobCalls).toContain('uninstall drain');
  });

  it('a drain job the operator disabled after setup finished is not enabled again', async () => {
    const checkout = readyRepo('{kind: manual}');
    const first = world({ checkoutRoot: checkout, answers: ['yes'], replies: ['no', 'no', 'no', 'no'] });
    await setupFirstRun(first.options);

    const second = world({
      checkoutRoot: checkout,
      stateRoot: first.options.stateRoot,
      answers: ['yes'],
      replies: ['no', 'no', 'no', 'no'],
    });
    second.options.jobs = { ...second.options.jobs, present: (id) => id === 'drain' };

    await setupFirstRun(second.options);

    expect(second.jobCalls).toEqual([]);
  });

  it('a record that cannot be written takes the install back', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['yes'] });
    run.options.jobs = {
      ...run.options.jobs,
      install: (id) => {
        run.jobCalls.push(`install ${id}`);
        writeFileSync(setupFile(run.options.stateRoot, run.options.identity), '{');
        return { ok: true, value: null };
      },
    };

    const outcome = await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual(['install drain', 'uninstall drain']);
    expect(outcome).toMatchObject({ kind: 'failed', step: 'job:drain', detail: 'setup-record-malformed' });
  });

  it('an installed drain job that was never enabled is found, and remove leaves it', async () => {
    const checkout = readyRepo('{kind: manual}');
    const run = world({ checkoutRoot: checkout, answers: ['yes', 'yes'], replies: ['no', 'no', 'no', 'no'] });
    run.options.jobs = { ...run.options.jobs, present: (id) => id === 'drain' };

    await setupFirstRun(run.options);

    expect(run.jobCalls).toEqual([]);
    expect(run.confirms).not.toContainEqual(['bots schedule install drain', 'bots enable drain']);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['job:drain']).toMatchObject({
      state: 'done',
      by: 'found',
      undo: null,
    });

    const remove = world({ checkoutRoot: checkout, stateRoot: run.options.stateRoot, answers: ['yes'] });
    remove.options.jobs = { ...remove.options.jobs, present: (id) => id === 'drain' };
    await removeFirstRun(remove.options);

    expect(remove.jobCalls).not.toContain('uninstall drain');
  });
});

describe('FS-06 the commit trigger is offered only for a git-hook bot', () => {
  it('no git-hook bot means no offer', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}'), answers: ['yes'] });

    await setupFirstRun(run.options);

    const offers = run.confirms.filter((commands) => commands.some((command) => command.includes('gitHookTrigger')));
    expect(offers).toEqual([]);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['commit-trigger']?.state).toBe('skipped');
  });

  it('a yes sets the key, names the hook installer and spawns nothing', async () => {
    const checkout = readyRepo('{kind: git-hook}');
    expect(gitHookBots(checkout)).toEqual(['one']);

    const run = world({ checkoutRoot: checkout, answers: ['yes', 'yes'] });

    await setupFirstRun(run.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(config.gitHookTrigger).toBe(true);
    expect(run.lines).toContain('bots: run bash .skilled/scripts/install-git-hooks.sh from the repository root to install the post-commit hook that queues these bots');
    expect(run.runs).toEqual([]);
    expect(run.interactive).toEqual([]);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['commit-trigger']?.files?.[0]?.keys).toEqual(['gitHookTrigger']);
  });

  it('a no leaves the key unset', async () => {
    const checkout = readyRepo('{kind: git-hook}');
    const run = world({ checkoutRoot: checkout, answers: ['yes', 'no'] });

    const outcome = await setupFirstRun(run.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(Object.keys(config)).not.toContain('gitHookTrigger');
    expect(outcome).toMatchObject({ step: 'commit-trigger' });
  });

  it('a routine that starts on a git hook counts as a git-hook bot', () => {
    const checkout = tempRepo();
    mkdirSync(join(checkout, 'bots', 'r'), { recursive: true });
    writeFileSync(
      join(checkout, 'bots', 'r', 'BOT.md'),
      [
        '---',
        'id: r',
        'routine:',
        '  what: note the change',
        '  starts:',
        '    - {kind: git-hook}',
        '  does: act',
        'runtime: {kind: cli-codex}',
        'isolation: shared',
        'delivery: local-only',
        'version: 1.0.0.0',
        '---',
        'Write a short note.',
        '',
      ].join('\n'),
    );

    // A routine renders its own trigger, so the file carries no trigger key and the start is the only source.
    const definition = readDefinition(join(checkout, 'bots', 'r', 'BOT.md'));
    expect(definition.ok).toBe(true);
    if (!definition.ok) return;
    expect(definition.value.routine?.starts).toEqual([{ kind: 'git-hook' }]);
    expect(gitHookBots(checkout)).toEqual(['r']);
  });
});

describe('FS-07 the screen is built from source after a yes', () => {
  it('a yes spawns one cargo build with --release --locked', async () => {
    const bin = binWith('cargo');
    const tree = crateTree();
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    await setupFirstRun(run.options);

    expect(run.interactive).toEqual([
      [
        join(bin, 'cargo'),
        'build',
        '--release',
        '--locked',
        '--manifest-path',
        join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml'),
      ],
    ]);
    expect(run.runs).toEqual([]);
  });

  it('a tree with no crate reads unavailable and never asks', async () => {
    const checkout = readyRepo('{kind: manual}');
    const run = world({ checkoutRoot: checkout, answers: ['yes'] });

    const before = await checkFirstRun(run.options);
    expect(before.ok).toBe(true);
    if (!before.ok) return;
    expect(before.value.rows.find((row) => row.id === 'screen')).toMatchObject({ state: 'unavailable' });

    await setupFirstRun(run.options);

    const builds = run.confirms.filter((commands) => commands.some((command) => command.startsWith('cargo build')));
    expect(builds).toEqual([]);

    const after = await checkFirstRun(run.options);
    expect(after.ok).toBe(true);
    if (!after.ok) return;
    expect(after.value.document.steps.find((step) => step.id === 'screen')).toMatchObject({ state: 'unavailable' });
    // An unavailable step is settled, so the screen is never a row that keeps the document's next command set.
    const unsettled = after.value.document.steps.filter((step) => !firstRunSettled(step.state));
    expect(unsettled.map((step) => step.id)).not.toContain('screen');
  });

  it.each(['no', '', 'y'])('the answer %j spawns no build and the run goes on', async (answer) => {
    const bin = binWith('cargo');
    const tree = crateTree();
    const build = `cargo build --release --locked --manifest-path ${join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml')}`;
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', answer],
      replies: ['no', 'no', 'no', 'no'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    const outcome = await setupFirstRun(run.options);

    expect(run.interactive).toEqual([]);
    expect(outcome).toEqual({ kind: 'done' });
    expect(run.asks).toContain('Set up telegram now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up slack now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up signal now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up whatsapp now? yes, no or later [later]: ');

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps.screen).toMatchObject({
      state: 'skipped',
      detail: screenLater(SCREEN_NO, build),
    });
  });

  it('missing cargo plans brew install rust and records its undo at once', async () => {
    const bin = binWith('brew');
    const tree = crateTree();
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    const plan = await planFirstRun(run.options);
    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.value).toContain('brew install rust');

    const outcome = await setupFirstRun(run.options);

    expect(run.runs[0]).toEqual([join(bin, 'brew'), 'install', 'rust']);
    expect(outcome).toMatchObject({ kind: 'failed', step: 'screen', detail: 'cargo is not on PATH' });
    expect(run.interactive).toEqual([]);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const entry = record.value.scopes[FIRST_RUN_SCOPE]?.steps['tool:cargo'];
    expect(entry?.by).toBe('setup');
    expect(entry?.undo).toEqual({ kind: 'brew', tool: 'cargo' });
  });

  it('cargo already on the machine records no brew undo', async () => {
    const bin = binWith('cargo');
    const tree = crateTree();
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    await setupFirstRun(run.options);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const entry = record.value.scopes[FIRST_RUN_SCOPE]?.steps['tool:cargo'];
    expect(entry?.undo).toBeNull();
    expect(entry?.by).toBe('found');
    expect(run.runs).toEqual([]);
  });

  it('a declined brew install rust skips the screen and the run goes on', async () => {
    const bin = binWith('brew');
    const tree = crateTree();
    const build = `cargo build --release --locked --manifest-path ${join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml')}`;
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'no'],
      replies: ['no', 'no', 'no', 'no'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    const outcome = await setupFirstRun(run.options);

    // The install is its own question, so a declined brew leaves the screen to the one command that builds it later.
    expect(run.runs).toEqual([]);
    expect(run.interactive).toEqual([]);
    expect(run.confirms).toContainEqual(['brew install rust']);
    expect(outcome).toEqual({ kind: 'done' });

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['tool:cargo']).toMatchObject({
      state: 'skipped',
      detail: CARGO_NO,
    });
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps.screen).toMatchObject({
      state: 'skipped',
      detail: screenLater(CARGO_NO, build),
    });
  });

  it('a tree with no crate leaves nothing open once the channels are answered', async () => {
    const checkout = readyRepo('{kind: manual}');
    const run = world({ checkoutRoot: checkout, answers: ['yes'], replies: ['no', 'no', 'no', 'no'] });
    await setupFirstRun(run.options);

    const fresh = world({ checkoutRoot: checkout, stateRoot: run.options.stateRoot });
    fresh.installed.add('drain');
    const checked = await checkFirstRun(fresh.options);

    // A tree with no crate can never build, so the screen must not keep the document's next command set.
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.exit).toBe(0);
    expect(checked.value.document.next).toBeNull();
    expect(checked.value.document.steps.find((step) => step.id === 'screen')).toMatchObject({ state: 'unavailable' });
  });

  it('with neither cargo nor brew the tool step prints the manual line', async () => {
    const tree = crateTree();
    const build = `cargo build --release --locked --manifest-path ${join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml')}`;
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      replies: ['no', 'no', 'no', 'no'],
      skilledTree: tree,
      pathDirs: [binWith()],
    });

    await setupFirstRun(run.options);

    expect(run.lines).toContain('install cargo from https://formulae.brew.sh/formula/rust, then run this again');
    expect(run.runs).toEqual([]);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['tool:cargo']).toMatchObject({
      state: 'skipped',
      detail: CARGO_NONE,
    });
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps.screen).toMatchObject({
      state: 'skipped',
      detail: screenLater(CARGO_NONE, build),
    });
  });

  it('a declined build still asks every channel and the check then reads exit 0', async () => {
    const bin = binWith('cargo');
    const tree = crateTree();
    const build = `cargo build --release --locked --manifest-path ${join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml')}`;
    const checkout = readyRepo('{kind: manual}');
    const run = world({
      checkoutRoot: checkout,
      answers: ['yes', 'no'],
      replies: ['no', 'no', 'no', 'no'],
      skilledTree: tree,
      pathDirs: [bin],
    });

    await setupFirstRun(run.options);

    expect(run.asks).toContain('Set up telegram now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up slack now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up signal now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up whatsapp now? yes, no or later [later]: ');
    expect(run.interactive).toEqual([]);

    const fresh = world({ checkoutRoot: checkout, stateRoot: run.options.stateRoot, skilledTree: tree, pathDirs: [bin] });
    fresh.installed.add('drain');
    const checked = await checkFirstRun(fresh.options);

    // A declined build is the operator's answer, so the check still prints the one line that builds the screen later.
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.exit).toBe(0);
    expect(checked.value.document.next).toBeNull();
    expect(checked.value.document.steps.find((step) => step.id === 'screen')).toMatchObject({
      state: 'skipped',
      detail: screenLater(SCREEN_NO, build),
    });
  });

  it('with neither cargo nor brew every channel is still asked and the check then reads exit 0', async () => {
    const empty = binWith();
    const tree = crateTree();
    const build = `cargo build --release --locked --manifest-path ${join(tree, '.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml')}`;
    const checkout = readyRepo('{kind: manual}');
    const run = world({
      checkoutRoot: checkout,
      answers: ['yes'],
      replies: ['no', 'no', 'no', 'no'],
      skilledTree: tree,
      pathDirs: [empty],
    });

    await setupFirstRun(run.options);

    expect(run.asks).toContain('Set up telegram now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up slack now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up signal now? yes, no or later [later]: ');
    expect(run.asks).toContain('Set up whatsapp now? yes, no or later [later]: ');
    expect(run.runs).toEqual([]);

    const fresh = world({
      checkoutRoot: checkout,
      stateRoot: run.options.stateRoot,
      skilledTree: tree,
      pathDirs: [empty],
    });
    fresh.installed.add('drain');
    const checked = await checkFirstRun(fresh.options);

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.exit).toBe(0);
    expect(checked.value.document.next).toBeNull();
    expect(checked.value.document.steps.find((step) => step.id === 'screen')).toMatchObject({
      state: 'skipped',
      detail: screenLater(CARGO_NONE, build),
    });
  });

  it('a failed brew install records no undo', async () => {
    const tree = crateTree();
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes'],
      skilledTree: tree,
      pathDirs: [binWith('brew')],
    });
    run.options.host = {
      ...run.options.host,
      run: (argv) => {
        run.runs.push(argv);
        return { status: 1, stdout: '', stderr: '' };
      },
    };

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'tool:cargo' });
    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['tool:cargo']?.undo).toBeNull();
  });

  it('a failed build reads failed', async () => {
    const tree = crateTree();
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes', 'yes'],
      skilledTree: tree,
      pathDirs: [binWith('cargo')],
    });
    run.options.io = {
      ...run.options.io,
      runInteractive: (argv) => {
        run.interactive.push(argv);
        return 1;
      },
    };

    const outcome = await setupFirstRun(run.options);

    expect(outcome).toEqual({ kind: 'failed', step: 'screen', detail: 'cargo build exited 1' });
  });
});

describe('FS-08 one question per channel', () => {
  it('a yes for telegram calls setupChannel once', async () => {
    const setupCalls: string[] = [];
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      replies: ['yes', 'no', 'no', 'no'],
    });
    // The fake check exits 1 for every channel, so no channel reads as done and every offer is made.
    const channels: ChannelSeams = {
      setup: async (options) => {
        setupCalls.push(options.channel);
        return { kind: 'done' };
      },
      check: async (options) => ({
        ok: true,
        value: {
          rows: [],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };
    run.options.channels = channels;

    await setupFirstRun(run.options);

    expect(setupCalls).toEqual(['telegram']);
    expect(run.asks).toContain('Set up telegram now? yes, no or later [later]: ');

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['channel:telegram']?.state).toBe('done');
  });

  it('a no records skipped so the check stops counting it', async () => {
    const setupCalls: string[] = [];
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      replies: ['no', 'later', 'no', 'no'],
    });
    const channels: ChannelSeams = {
      setup: async (options) => {
        setupCalls.push(options.channel);
        return { kind: 'done' };
      },
      check: async (options) => ({
        ok: true,
        value: {
          rows: [],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };
    run.options.channels = channels;

    await setupFirstRun(run.options);

    expect(setupCalls).toEqual([]);

    const record = readSetupRecord(run.options.stateRoot, run.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]?.steps['channel:telegram']).toMatchObject({
      state: 'skipped',
      detail: CHANNEL_NO,
    });

    const checked = await checkFirstRun(run.options);
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'channel:telegram')).toMatchObject({ state: 'skipped' });
    expect(checked.value.rows.find((row) => row.id === 'channel:slack')).toMatchObject({ state: 'missing' });
  });

  it('a pending channel names its first unfinished step in the check', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}') });
    run.options.channels = {
      setup: async () => ({ kind: 'done' }),
      check: async (options) => ({
        ok: true,
        value: {
          rows: [
            { id: 'secret', state: 'done', by: 'found', detail: null, commands: [] },
            { id: 'roster', state: 'missing', by: null, detail: 'no owner in the roster', commands: [] },
          ],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };

    const checked = await checkFirstRun(run.options);
    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'channel:telegram')).toMatchObject({
      state: 'missing',
      detail: 'roster: no owner in the roster',
    });
  });

  it('a later lets the run go on to the next channel', async () => {
    const setupCalls: string[] = [];
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      replies: ['later', 'yes', 'no', 'no'],
    });
    const channels: ChannelSeams = {
      setup: async (options) => {
        setupCalls.push(options.channel);
        return { kind: 'done' };
      },
      check: async (options) => ({
        ok: true,
        value: {
          rows: [],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };
    run.options.channels = channels;

    await setupFirstRun(run.options);

    expect(setupCalls).toEqual(['slack']);
  });

  it('a channel that waits stops the run there', async () => {
    const setupCalls: string[] = [];
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      replies: ['yes'],
    });
    const channels: ChannelSeams = {
      setup: async (options) => {
        setupCalls.push(options.channel);
        return { kind: 'waiting', step: 'link', detail: 'setup-waiting' };
      },
      check: async (options) => ({
        ok: true,
        value: {
          rows: [],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };
    run.options.channels = channels;

    const outcome = await setupFirstRun(run.options);

    expect(setupCalls).toEqual(['telegram']);
    expect(outcome).toMatchObject({ kind: 'waiting', step: 'channel:telegram' });
    expect(run.asks).not.toContain('Set up slack now? yes, no or later [later]: ');
  });
});

/**
 * A checkout setup has already taken from nothing to a first bot, so a removal
 * case starts from the record setup itself wrote.
 *
 * The checkout has no remote, so the config gains the identity key and a
 * removal has a key of setup's own to trim. The three yes answers are the
 * config, the bot and the drain job, and every channel is left for later.
 *
 * @returns The checkout root and the world that ran setup.
 */
async function fullSetup(): Promise<{ checkout: string; w: World }> {
  const checkout = tempRepo();
  const w = world({ checkoutRoot: checkout, answers: ['yes', 'yes', 'yes'] });
  await setupFirstRun(w.options);
  return { checkout, w };
}

describe('FS-10 remove reverses only what setup did', () => {
  it('remove uninstalls the drain job, deletes unchanged files and leaves the state root', async () => {
    const { checkout, w } = await fullSetup();
    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });

    await removeFirstRun(remove.options);

    expect(remove.jobCalls).toContain('uninstall drain');
    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(false);
    expect(existsSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'))).toBe(false);
    expect(existsSync(identityStatePaths(remove.options.stateRoot, remove.options.identity).base)).toBe(true);
    expect(remove.lines).toContain(
      `bots: the state root stays at ${remove.options.stateRoot}; remove it by hand if you no longer need it`,
    );

    const record = readSetupRecord(remove.options.stateRoot, remove.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]).toBeUndefined();
  });

  it('an edited BOT.md is kept and says so', async () => {
    const { checkout, w } = await fullSetup();
    const bot = join(checkout, 'bots', 'nightly-report', 'BOT.md');
    writeFileSync(bot, `${readFileSync(bot, 'utf8')}\nEdited.\n`);

    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(existsSync(bot)).toBe(true);
    expect(remove.lines).toContain('bots: kept bots/nightly-report/BOT.md: it changed since setup wrote it');
    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(false);
  });

  it('an edited BOT.md never appears in the plan the yes covers', async () => {
    const { checkout, w } = await fullSetup();
    const bot = join(checkout, 'bots', 'nightly-report', 'BOT.md');
    writeFileSync(bot, `${readFileSync(bot, 'utf8')}\nEdited.\n`);

    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    // The plan is the whole of what the one yes approves, so an edit made before it is shown must not be in it.
    expect(remove.confirms.flat()).not.toContain('delete bots/nightly-report/BOT.md');
    expect(remove.confirms.flat()).toContain('delete bots/config.json');
  });

  it('a file edited after the plan was shown is still kept', async () => {
    const { checkout, w } = await fullSetup();
    const bot = join(checkout, 'bots', 'nightly-report', 'BOT.md');
    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });

    // The edit lands between the plan and the delete, so only the check just before the delete can catch it.
    const confirm = remove.options.io.confirm;
    remove.options.io = {
      ...remove.options.io,
      confirm: async (commands) => {
        writeFileSync(bot, `${readFileSync(bot, 'utf8')}\nEdited.\n`);
        return confirm(commands);
      },
    };

    await removeFirstRun(remove.options);

    expect(existsSync(bot)).toBe(true);
    expect(remove.lines).toContain('bots: kept bots/nightly-report/BOT.md: it changed since setup wrote it');
    expect(readFileSync(bot, 'utf8').endsWith('Edited.\n')).toBe(true);
  });

  it('a config setup only added keys to loses just those keys', async () => {
    const checkout = tempRepo();
    writeConfig(checkout, { defaultIsolation: 'shared' });
    const setup = world({ checkoutRoot: checkout, answers: ['yes', 'yes', 'yes'] });
    await setupFirstRun(setup.options);

    const remove = world({ checkoutRoot: checkout, stateRoot: setup.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(JSON.parse(readConfigText(checkout))).toEqual({ defaultIsolation: 'shared' });
  });

  it('a brew tool setup installed is removed only after its own yes', async () => {
    const bin = binWith('brew');
    const first = await fullSetup();
    updateSetupScope(first.w.options.stateRoot, first.w.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        'tool:cargo': {
          state: 'done',
          by: 'setup',
          at: '2026-12-01T10:00:00.000Z',
          detail: null,
          undo: { kind: 'brew', tool: 'cargo' },
        },
      },
    }));

    const declined = world({
      checkoutRoot: first.checkout,
      stateRoot: first.w.options.stateRoot,
      answers: ['yes', 'no'],
      pathDirs: [bin],
    });
    await removeFirstRun(declined.options);

    expect(declined.runs.some((argv) => argv.includes('uninstall'))).toBe(false);
    expect(declined.lines).toContain('bots: kept rust');

    const second = await fullSetup();
    updateSetupScope(second.w.options.stateRoot, second.w.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        'tool:cargo': {
          state: 'done',
          by: 'setup',
          at: '2026-12-01T10:00:00.000Z',
          detail: null,
          undo: { kind: 'brew', tool: 'cargo' },
        },
      },
    }));

    const accepted = world({
      checkoutRoot: second.checkout,
      stateRoot: second.w.options.stateRoot,
      answers: ['yes', 'yes'],
      pathDirs: [bin],
    });
    await removeFirstRun(accepted.options);

    expect(accepted.runs).toContainEqual([join(bin, 'brew'), 'uninstall', 'rust']);
  });

  it('a tool that was there before setup is never removed', async () => {
    const bin = binWith('brew');
    const { checkout, w } = await fullSetup();
    updateSetupScope(w.options.stateRoot, w.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        'tool:cargo': { state: 'done', by: 'found', at: '2026-12-01T10:00:00.000Z', detail: null, undo: null },
      },
    }));

    const remove = world({
      checkoutRoot: checkout,
      stateRoot: w.options.stateRoot,
      answers: ['yes', 'yes'],
      pathDirs: [bin],
    });
    await removeFirstRun(remove.options);

    expect(remove.runs).toEqual([]);
  });

  it.each(['no', '', 'y'])('the answer %j changes nothing', async (answer) => {
    const { checkout, w } = await fullSetup();
    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: [answer] });

    const outcome = await removeFirstRun(remove.options);

    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(true);
    expect(existsSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'))).toBe(true);
    expect(remove.jobCalls).not.toContain('uninstall drain');
    expect(remove.lines).toContain('bots: nothing changed');
    expect(outcome).toMatchObject({ kind: 'waiting' });

    const record = readSetupRecord(remove.options.stateRoot, remove.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    expect(record.value.scopes[FIRST_RUN_SCOPE]).toBeDefined();
  });

  it('remove walks the table backwards so a trim goes before the delete of the file it trims', async () => {
    const checkout = tempRepo();
    mkdirSync(join(checkout, 'bots', 'one'), { recursive: true });
    writeFileSync(
      join(checkout, 'bots', 'one', 'BOT.md'),
      [
        '---',
        'id: one',
        'trigger: {kind: git-hook}',
        'runtime: {kind: cli-codex}',
        'isolation: shared',
        'delivery: local-only',
        'version: 1.0.0.0',
        '---',
        'Write a short note.',
        '',
      ].join('\n'),
    );

    const setup = world({
      checkoutRoot: checkout,
      answers: ['yes', 'yes', 'yes'],
      replies: ['no', 'no', 'no', 'no'],
    });
    await setupFirstRun(setup.options);

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(config.gitHookTrigger).toBe(true);

    const remove = world({ checkoutRoot: checkout, stateRoot: setup.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    // The commit trigger edited the config the config step wrote, so the trim has to run before the delete.
    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(false);
    expect(existsSync(join(checkout, 'bots', 'one', 'BOT.md'))).toBe(true);
    expect(remove.confirms[0]).toEqual([
      'remove gitHookTrigger from bots/config.json',
      'bots schedule uninstall drain',
      'delete bots/config.json',
    ]);
  });

  it('an entry setup only found is never undone, even with an undo and files', async () => {
    const { checkout, w } = await fullSetup();
    const bin = binWith('brew');
    updateSetupScope(w.options.stateRoot, w.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        'tool:cargo': {
          state: 'done',
          by: 'found',
          at: '2026-12-01T10:00:00.000Z',
          detail: null,
          undo: { kind: 'brew', tool: 'cargo' },
        },
        bot: { ...s!.steps.bot, by: 'found' },
      },
    }));

    const remove = world({
      checkoutRoot: checkout,
      stateRoot: w.options.stateRoot,
      answers: ['yes', 'yes'],
      pathDirs: [bin],
    });
    await removeFirstRun(remove.options);

    // A step a live check found is not setup's own, so its undo and its files are never reversed.
    expect(remove.runs).toEqual([]);
    expect(existsSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'))).toBe(true);
    expect(remove.confirms.flat()).not.toContain('delete bots/nightly-report/BOT.md');
    expect(remove.confirms.flat()).not.toContain('brew uninstall rust');
  });

  it('a config edited after the plan was shown keeps the keys setup added', async () => {
    const checkout = tempRepo();
    writeConfig(checkout, { defaultIsolation: 'shared' });
    const setup = world({ checkoutRoot: checkout, answers: ['yes', 'yes', 'yes'] });
    await setupFirstRun(setup.options);

    const remove = world({ checkoutRoot: checkout, stateRoot: setup.options.stateRoot, answers: ['yes'] });
    const confirm = remove.options.io.confirm;
    remove.options.io = {
      ...remove.options.io,
      confirm: async (commands) => {
        const value = { ...(JSON.parse(readConfigText(checkout)) as Record<string, unknown>), note: 'edited' };
        writeFileSync(join(checkout, 'bots', 'config.json'), `${JSON.stringify(value, null, 2)}\n`);
        return confirm(commands);
      },
    };

    await removeFirstRun(remove.options);

    // The edit lands between the plan and the trim, so only the check just before the trim can catch it.
    expect(remove.lines).toContain('bots: kept bots/config.json: it changed since setup wrote it');
    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    expect(config.note).toBe('edited');
    expect(config.identity).toBe(proposedIdentity(checkout));
  });

  it('files survive a rerun, so remove still deletes what the first run wrote', async () => {
    const { checkout, w } = await fullSetup();

    const rerun = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    await setupFirstRun(rerun.options);

    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    // A rerun re-checks every step, so the record has to keep the files the first apply wrote.
    expect(existsSync(join(checkout, 'bots', 'config.json'))).toBe(false);
    expect(existsSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'))).toBe(false);
  });

  it('a declined re-apply keeps the files the first apply recorded', async () => {
    const { checkout, w } = await fullSetup();
    const record = readSetupRecord(w.options.stateRoot, w.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const files = record.value.scopes[FIRST_RUN_SCOPE]?.steps.config?.files;

    const config = JSON.parse(readConfigText(checkout)) as Record<string, unknown>;
    delete config.defaultIsolation;
    writeFileSync(join(checkout, 'bots', 'config.json'), `${JSON.stringify(config, null, 2)}\n`);

    const rerun = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['no'] });
    const outcome = await setupFirstRun(rerun.options);

    // A declined re-apply writes nothing, so the files the first apply recorded have to survive it.
    expect(outcome).toMatchObject({ step: 'config' });
    const after = readSetupRecord(rerun.options.stateRoot, rerun.options.identity);
    expect(after.ok).toBe(true);
    if (!after.ok) return;
    expect(after.value.scopes[FIRST_RUN_SCOPE]?.steps.config?.files).toEqual(files);
  });

  it('a failed brew uninstall keeps the scope and the tool entry for a rerun', async () => {
    const bin = binWith('brew');
    const { checkout, w } = await fullSetup();
    updateSetupScope(w.options.stateRoot, w.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        'tool:cargo': {
          state: 'done',
          by: 'setup',
          at: '2026-12-01T10:00:00.000Z',
          detail: null,
          undo: { kind: 'brew', tool: 'cargo' },
        },
      },
    }));

    const remove = world({
      checkoutRoot: checkout,
      stateRoot: w.options.stateRoot,
      answers: ['yes', 'yes'],
      pathDirs: [bin],
    });
    remove.options.host = {
      ...remove.options.host,
      run: (argv) => {
        remove.runs.push(argv);
        return { status: 1, stdout: '', stderr: '' };
      },
    };

    const outcome = await removeFirstRun(remove.options);

    expect(outcome).toEqual({ kind: 'failed', step: 'remove', detail: 'brew uninstall rust exited 1' });
    const record = readSetupRecord(remove.options.stateRoot, remove.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const scope = record.value.scopes[FIRST_RUN_SCOPE];
    expect(scope).toBeDefined();
    expect(scope?.steps['tool:cargo']?.undo).toEqual({ kind: 'brew', tool: 'cargo' });
    // The steps before the tool were undone, so the tool entry is all a rerun has left to reverse.
    expect(scope?.steps.bot).toBeUndefined();
    expect(scope?.steps.config).toBeUndefined();
    expect(remove.lines.some((line) => line.startsWith('bots: the state root stays at'))).toBe(false);
  });

  it('a channel setup linked says it stays, and only that one', async () => {
    const { checkout, w } = await fullSetup();
    // The second run finds the config and the bot already there, so the only questions left are the channels.
    const first = world({
      checkoutRoot: checkout,
      stateRoot: w.options.stateRoot,
      answers: ['yes'],
      replies: ['yes', 'no', 'no', 'no'],
    });
    const setupCalls: string[] = [];
    const channels: ChannelSeams = {
      setup: async (options) => {
        setupCalls.push(options.channel);
        return { kind: 'done' };
      },
      check: async (options) => ({
        ok: true,
        value: {
          rows: [],
          document: { version: 1, scope: `channel:${options.channel}`, steps: [], next: 'x' },
          exit: 1,
        },
      }),
    };
    first.options.channels = channels;
    await setupFirstRun(first.options);

    const remove = world({ checkoutRoot: checkout, stateRoot: first.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(setupCalls).toEqual(['telegram']);
    expect(remove.lines).toContain('bots: telegram stays set up; bots channel setup telegram --remove undoes it');
    expect(remove.lines.some((line) => line.includes('slack stays set up'))).toBe(false);
  });

  it('a remove that stops drops only the steps it undid', async () => {
    const { checkout, w } = await fullSetup();
    const stopped = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    stopped.options.jobs = {
      ...stopped.options.jobs,
      uninstall: (id) => {
        stopped.jobCalls.push(`uninstall ${id}`);
        return { ok: false, reason: 'job-refused', detail: 'test' };
      },
    };

    const outcome = await removeFirstRun(stopped.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'remove' });
    const record = readSetupRecord(stopped.options.stateRoot, stopped.options.identity);
    expect(record.ok).toBe(true);
    if (!record.ok) return;
    const scope = record.value.scopes[FIRST_RUN_SCOPE];
    // The job comes first in reverse order, so nothing after it ran and every entry is still there to undo.
    expect(scope?.steps['job:drain']).toBeDefined();
    expect(scope?.steps.bot).toBeDefined();
    expect(scope?.steps.config).toBeDefined();

    const second = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    const done = await removeFirstRun(second.options);

    expect(done).toEqual({ kind: 'done' });
    const after = readSetupRecord(second.options.stateRoot, second.options.identity);
    expect(after.ok).toBe(true);
    if (!after.ok) return;
    expect(after.value.scopes[FIRST_RUN_SCOPE]).toBeUndefined();
  });
});

describe('FS-10 containment keeps every write and delete inside the checkout', () => {
  it('a bots link refuses the config write', async () => {
    const checkout = tempRepo();
    const outside = tempDir('bots-outside-');
    symlinkSync(outside, join(checkout, 'bots'));

    const run = world({ checkoutRoot: checkout, answers: ['yes'] });
    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'config' });
    expect(outcome.kind === 'failed' ? outcome.detail : null).toMatch(/^config-path-outside/);
    expect(existsSync(join(outside, 'config.json'))).toBe(false);
  });

  it('a bots link refuses the commit-trigger write', async () => {
    const checkout = readyRepo('{kind: git-hook}');
    const outside = tempDir('bots-outside-');
    cpSync(join(checkout, 'bots'), outside, { recursive: true });
    rmSync(join(checkout, 'bots'), { recursive: true });
    symlinkSync(outside, join(checkout, 'bots'));

    const run = world({ checkoutRoot: checkout, answers: ['yes', 'yes'] });
    const outcome = await setupFirstRun(run.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'commit-trigger' });
    expect(outcome.kind === 'failed' ? outcome.detail : null).toMatch(/^config-path-outside/);
    const config = JSON.parse(readFileSync(join(outside, 'config.json'), 'utf8')) as Record<string, unknown>;
    expect(Object.keys(config)).not.toContain('gitHookTrigger');
  });

  it('a bot folder swapped for a link keeps the outside file', async () => {
    const { checkout, w } = await fullSetup();
    const outside = tempDir('bots-outside-');
    cpSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'), join(outside, 'BOT.md'));
    rmSync(join(checkout, 'bots', 'nightly-report'), { recursive: true });
    symlinkSync(outside, join(checkout, 'bots', 'nightly-report'));

    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(existsSync(join(outside, 'BOT.md'))).toBe(true);
    expect(remove.confirms.flat()).not.toContain('delete bots/nightly-report/BOT.md');
    expect(remove.lines).toContain(
      'bots: kept bots/nightly-report/BOT.md: it is not a file setup writes inside this checkout',
    );
  });

  it('a link swapped in after the plan was shown still keeps the outside file', async () => {
    const { checkout, w } = await fullSetup();
    const outside = tempDir('bots-outside-');
    cpSync(join(checkout, 'bots', 'nightly-report', 'BOT.md'), join(outside, 'BOT.md'));

    const remove = world({ checkoutRoot: checkout, stateRoot: w.options.stateRoot, answers: ['yes'] });
    const confirm = remove.options.io.confirm;
    remove.options.io = {
      ...remove.options.io,
      confirm: async (commands) => {
        rmSync(join(checkout, 'bots', 'nightly-report'), { recursive: true });
        symlinkSync(outside, join(checkout, 'bots', 'nightly-report'));
        return confirm(commands);
      },
    };

    await removeFirstRun(remove.options);

    expect(existsSync(join(outside, 'BOT.md'))).toBe(true);
  });

  it('a bots link swapped in after the plan keeps the outside config untrimmed', async () => {
    const checkout = tempRepo();
    writeConfig(checkout, { defaultIsolation: 'shared' });
    const setup = world({ checkoutRoot: checkout, answers: ['yes', 'yes', 'yes'] });
    await setupFirstRun(setup.options);

    const outside = tempDir('bots-outside-');
    const remove = world({ checkoutRoot: checkout, stateRoot: setup.options.stateRoot, answers: ['yes'] });
    const confirm = remove.options.io.confirm;
    remove.options.io = {
      ...remove.options.io,
      confirm: async (commands) => {
        cpSync(join(checkout, 'bots'), outside, { recursive: true });
        rmSync(join(checkout, 'bots'), { recursive: true });
        symlinkSync(outside, join(checkout, 'bots'));
        return confirm(commands);
      },
    };

    await removeFirstRun(remove.options);

    const config = JSON.parse(readFileSync(join(outside, 'config.json'), 'utf8')) as Record<string, unknown>;
    expect(config.identity).toBe(proposedIdentity(checkout));
  });

  it('a recorded path outside the checkout is never deleted', async () => {
    const checkout = join(tempDir('bots-parent-'), 'repo');
    mkdirSync(checkout);
    execFileSync('git', ['-C', checkout, 'init', '-q']);

    const setup = world({ checkoutRoot: checkout, answers: ['yes', 'yes', 'yes'] });
    await setupFirstRun(setup.options);

    const victim = join(dirname(checkout), 'victim.txt');
    writeFileSync(victim, 'keep me\n');
    updateSetupScope(setup.options.stateRoot, setup.options.identity, FIRST_RUN_SCOPE, (s) => ({
      ...s!,
      steps: {
        ...s!.steps,
        state: { ...s!.steps.state, files: [{ path: '../victim.txt', sha256: sha256('keep me\n') }] },
      },
    }));

    const remove = world({ checkoutRoot: checkout, stateRoot: setup.options.stateRoot, answers: ['yes'] });
    await removeFirstRun(remove.options);

    expect(existsSync(victim)).toBe(true);
    expect(remove.confirms.flat()).not.toContain('delete ../victim.txt');
    expect(remove.lines).toContain('bots: kept ../victim.txt: it is not a file setup writes inside this checkout');
  });

  it("checkoutFile accepts only setup's own two kinds of file", () => {
    const checkout = tempRepo();

    expect(checkoutFile(checkout, 'bots/config.json')).toEqual({
      ok: true,
      value: join(checkout, 'bots', 'config.json'),
    });
    expect(checkoutFile(checkout, 'bots/nightly-report/BOT.md')).toEqual({
      ok: true,
      value: join(checkout, 'bots', 'nightly-report', 'BOT.md'),
    });
    for (const rel of ['../victim.txt', 'bots/../../x/BOT.md', 'bots/Bad Id/BOT.md', 'bots/config.json.bak']) {
      expect(checkoutFile(checkout, rel)).toMatchObject({ ok: false, reason: 'path-outside' });
    }
  });
});

describe('the font row finds JetBrainsMono Nerd Font and offers its install after a yes', () => {
  /** A font folder holding the named files. */
  function fontFolder(...names: string[]): string {
    const folder = tempDir('bots-fonts-');
    for (const name of names) writeFileSync(join(folder, name), '');
    return folder;
  }

  function fontStep(run: World) {
    const step = firstRunSteps(run.options).find((candidate) => candidate.id === 'font');
    if (step === undefined) throw new Error('no font step');
    return step;
  }

  it('comes right after the screen row', () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}') });
    const ids = firstRunSteps(run.options).map((step) => step.id);
    expect(ids.indexOf('font')).toBe(ids.indexOf('screen') + 1);
  });

  it('passes when a Nerd Font file is in either folder', async () => {
    for (const name of ['JetBrainsMonoNerdFont-Regular.ttf', 'JetBrainsMonoNerdFont-Bold.otf']) {
      const run = world({
        checkoutRoot: readyRepo('{kind: manual}'),
        fonts: { platform: 'darwin', folders: [tempDir('bots-empty-'), fontFolder(name)] },
      });
      expect(await fontStep(run).check()).toEqual({ state: 'done', detail: null });
    }
  });

  it('warns for a face whose family is not the JetBrainsMono NF the window asks for', async () => {
    const names = [
      'JetBrainsMono-Regular.ttf',
      'JetBrainsMonoNLNerdFont-Regular.ttf',
      'JetBrainsMonoNerdFontMono-Regular.ttf',
      'JetBrainsMonoNerdFontPropo-Regular.ttf',
      'JetBrains Mono Regular Nerd Font Complete.ttf',
    ];
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      fonts: { platform: 'darwin', folders: [fontFolder(...names)] },
    });
    expect((await fontStep(run).check()).state).toBe('missing');
  });

  it('warns with the brew command when only plain JetBrains Mono is there', async () => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      pathDirs: [binWith('brew')],
      fonts: { platform: 'darwin', folders: [fontFolder('JetBrainsMono-Regular.ttf'), join(tempDir('bots-gone-'), 'absent')] },
    });
    expect(await fontStep(run).check()).toEqual({ state: 'missing', detail: FONT_INSTALL });
    expect(fontStep(run).commands()).toEqual([FONT_INSTALL]);
  });

  it('reads unavailable off macOS, which keeps nothing open', async () => {
    const run = world({ checkoutRoot: readyRepo('{kind: manual}') });
    const check = await fontStep(run).check();
    expect(check.state).toBe('unavailable');
    expect(firstRunSettled(check.state)).toBe(true);
    expect(fontStep(run).commands()).toEqual([]);
  });

  it('a yes runs the cask install', async () => {
    const bin = binWith('brew');
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      pathDirs: [bin],
      fonts: { platform: 'darwin', folders: [fontFolder()] },
    });
    expect(await fontStep(run).apply()).toEqual({ state: 'done', detail: null, undo: null });
    expect(run.confirms).toEqual([[FONT_INSTALL]]);
    expect(run.runs).toEqual([[join(bin, 'brew'), 'install', '--cask', 'font-jetbrains-mono-nerd-font']]);
  });

  it.each(['no', '', 'y'])('the answer %j installs nothing and records the step skipped', async (answer) => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: [answer],
      pathDirs: [binWith('brew')],
      fonts: { platform: 'darwin', folders: [fontFolder()] },
    });
    expect(await fontStep(run).apply()).toEqual({ state: 'skipped', detail: FONT_NO });
    expect(run.runs).toEqual([]);
  });

  it('without brew prints the manual line and installs nothing', async () => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      fonts: { platform: 'darwin', folders: [fontFolder()] },
    });
    expect(fontStep(run).commands()).toEqual([]);
    expect(await fontStep(run).apply()).toEqual({ state: 'skipped', detail: FONT_NONE });
    expect(run.confirms).toEqual([]);
    expect(run.runs).toEqual([]);
    expect(run.lines.join('\n')).toContain('font-jetbrains-mono-nerd-font');
  });

  it('a recorded no keeps the check settled', async () => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      fonts: { platform: 'darwin', folders: [fontFolder()] },
    });
    const recorded = updateSetupScope(run.options.stateRoot, run.options.identity, FIRST_RUN_SCOPE, () => ({
      startedAt: '2026-12-01T10:00:00.000Z',
      updatedAt: '2026-12-01T10:00:00.000Z',
      steps: { font: { state: 'skipped', by: 'setup', at: '2026-12-01T10:00:00.000Z', detail: FONT_NO, undo: null } },
    }));
    expect(recorded.ok).toBe(true);
    expect(await fontStep(run).check()).toEqual({ state: 'skipped', detail: FONT_NO });
  });

  it('a failed install reads failed with its exit', async () => {
    const run = world({
      checkoutRoot: readyRepo('{kind: manual}'),
      answers: ['yes'],
      pathDirs: [binWith('brew')],
      fonts: { platform: 'darwin', folders: [fontFolder()] },
    });
    run.options.host.run = () => ({ status: 1, stdout: '', stderr: 'boom' });
    expect(await fontStep(run).apply()).toEqual({ state: 'failed', detail: `${FONT_INSTALL} exited 1` });
  });
});
