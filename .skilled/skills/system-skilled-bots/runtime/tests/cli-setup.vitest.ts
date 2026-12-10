// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Setup Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// The bots setup verb and the routes that reach it. The FS-11 cases read a
// shipped doctor asset or route manifest as text, so a route that drifts back
// to a writing form fails here without running setup on this machine. The
// FS-01 and FS-09 cases drive the verb in process over a temp checkout, a temp
// state root and fake host, job and checker seams, so no case installs, builds,
// reaches launchd or the network, or writes the real state root.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';
import { parse as parseYaml } from 'yaml';

import { firstRunIdentity } from '../lib/first-run-setup.js';
import { readRepoConfig } from '../lib/repo-config.js';
import { setupFile, userStateRoot } from '../lib/state-root.js';
import { BOTS_CLI } from './runner-support.js';
import { cleanupTemp, isolatedEnv, tempDir, tempRepo } from './support.js';

afterEach(cleanupTemp);

const DOCTOR = join(import.meta.dirname, '..', '..', '..', '..', 'commands', 'doctor');

/** The two workflow assets that carry the read-only setup leg. */
const BOTS_WORKFLOWS = ['assets/doctor-bots-auto.yaml', 'assets/doctor-bots-confirm.yaml'];

/** One route row from the doctor manifest, narrowed to the fields these tests read. */
interface DoctorRoute {
  command: string;
  mutating: string;
  script_invocations?: string[];
}

/** Read one doctor file as text, so a missing or renamed file fails the test that needs it. */
function doctorFile(relative: string): string {
  return readFileSync(join(DOCTOR, relative), 'utf8');
}

/**
 * The verb body this suite drives, loaded once from the CLI.
 *
 * A spawned CLI takes its tty and its seams from the process, so every case
 * calls the verb here and hands it both.
 */
const cli = createRequire(import.meta.url)(BOTS_CLI) as {
  runSetupVerb(argv: string[], io: Record<string, unknown>): Promise<number>;
  parseArgs(argv: string[]): Record<string, unknown>;
  setupBarRefusal(argv: string[], env: NodeJS.ProcessEnv): string | null;
};

/** A stream the verb prints on, kept so a case reads what an operator would see. */
interface Sink {
  text: string;
  write(chunk: string): boolean;
}

/** A fresh stream for one run, so a case compares what each run printed. */
function sink(): Sink {
  return {
    text: '',
    write(chunk: string): boolean {
      this.text += chunk;
      return true;
    },
  };
}

/** One temp world a setup case runs in: a checkout, a state root and a tree with no crate. */
interface SetupWorld {
  checkout: string;
  state: string;
  env: NodeJS.ProcessEnv;
  tree: string;
}

/**
 * A temp checkout, a temp state root and a temp Skilled tree.
 *
 * The tree holds no crate, so the cargo and screen steps read skipped or
 * unavailable and no case can start a build.
 */
function setupWorld(): SetupWorld {
  const checkout = tempRepo();
  const state = tempDir('bots-xdg-');
  return { checkout, state, env: isolatedEnv(state), tree: tempDir('bots-tree-') };
}

/** Every file under a folder, walked through its subfolders. */
function filesBelow(folder: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) found.push(...filesBelow(path));
    else found.push(path);
  }
  return found;
}

/**
 * Every file under a root as its relative path and the sha256 of its bytes.
 *
 * A case compares the whole checkout before and after a run, so it proves a
 * run that only prints a plan wrote no file at all.
 */
function snapshot(root: string): string[] {
  const rows = filesBelow(root).map(
    (path) => `${relative(root, path)}:${createHash('sha256').update(readFileSync(path)).digest('hex')}`,
  );
  return rows.sort();
}

/** Every path under a root, relative to it and sorted, so a case compares a whole state root. */
function pathsBelow(root: string): string[] {
  return filesBelow(root)
    .map((path) => relative(root, path))
    .sort();
}

/** One step of the `--check --json` document. */
interface CheckStep {
  id: string;
  state: string;
  by: string | null;
  detail: string | null;
}

/** The document `setup --check --json` prints. */
interface CheckDocument {
  version: number;
  scope: string;
  steps: CheckStep[];
  next: string | null;
}

describe('FS-01 no tty prints every pending command and changes nothing', () => {
  it('says nothing changed when the first-run config confirmation is declined', async () => {
    const world = setupWorld();
    world.env.GITHUB_REPOSITORY = 'acme/widget';
    const before = snapshot(world.checkout);
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(['setup', '--repo', world.checkout, '--skilled-tree', world.tree], {
      env: world.env,
      stdout,
      stderr,
      tty: true,
      readLine: () => 'y',
    });

    expect(exit).toBe(5);
    expect(stderr.text).toBe('Type yes to run them: bots: nothing changed\nbots: setup-waiting: config: setup-waiting\n');
    expect(snapshot(world.checkout)).toEqual(before);
  }, 120_000);

  it('setup without a tty prints the plan and exits 4', async () => {
    const world = setupWorld();
    const before = snapshot(world.checkout);
    const stateBefore = pathsBelow(world.state);
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(['setup', '--repo', world.checkout, '--skilled-tree', world.tree], {
      env: world.env,
      stdout,
      stderr,
      tty: false,
    });

    expect(exit).toBe(4);
    expect(stderr.text).toContain('bots: setup-needs-tty: nothing changed');
    const lines = stdout.text.split('\n').filter((line) => line !== '');
    expect(lines.length).toBeGreaterThan(0);
    for (const line of lines) expect(line.startsWith('  ')).toBe(true);
    expect(lines).toContain('  write bots/config.json');
    expect(lines).toContain('  bots schedule install drain');
    expect(lines).toContain('  bots enable drain');
    expect(lines).toContain('  bots channel setup telegram');
    expect(snapshot(world.checkout)).toEqual(before);
    expect(pathsBelow(world.state)).toEqual(stateBefore);
  }, 120_000);

  it('remove without a tty exits 4 and prints no command', async () => {
    const world = setupWorld();
    const before = snapshot(world.checkout);
    const stateBefore = pathsBelow(world.state);
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(
      ['setup', '--remove', '--repo', world.checkout, '--skilled-tree', world.tree],
      { env: world.env, stdout, stderr, tty: false },
    );

    expect(exit).toBe(4);
    expect(stdout.text).toBe('');
    expect(stderr.text).toContain('bots: setup-needs-tty: nothing changed');
    expect(snapshot(world.checkout)).toEqual(before);
    expect(pathsBelow(world.state)).toEqual(stateBefore);
  }, 120_000);
});

describe('FS-01 guards refuse before any work', () => {
  // Each row is an argv the parser must refuse and the line it must print, so a
  // guard that stops refusing fails here rather than in a run that writes.
  const REFUSED: Array<[string[], string]> = [
    [['setup', '--check', '--remove'], 'setup takes --check or --remove, not both'],
    [['setup', '--json'], 'setup takes --json only with --check'],
    [['setup', '--remove', '--json'], 'setup takes --json only with --check'],
    [['setup', 'extra'], 'unexpected argument: extra'],
  ];

  it.each(REFUSED)('parseArgs refuses %j', (argv, error) => {
    expect(cli.parseArgs(argv)).toEqual({ error });
  });

  it('the child bar names bare setup and any option it carries', () => {
    const refusal = 'bots: child-write-refused: setup runs no write inside a bot run';
    // The bar reads the words leniently, so an option it does not know must not hide the verb.
    expect(cli.setupBarRefusal(['setup', '--bogus'], { SKILLED_BOT_RUN_ID: 'x' })).toBe(refusal);
    expect(cli.setupBarRefusal(['setup'], { SKILLED_BOT_RUN_ID: 'x' })).toBe(refusal);
    // An operator outside a bot run keeps the verb.
    expect(cli.setupBarRefusal(['setup'], {})).toBeNull();
  });

  it('the verb refuses a bot child before it parses or checks anything', async () => {
    const world = setupWorld();
    const before = snapshot(world.checkout);
    const stateBefore = pathsBelow(world.state);
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(['setup', '--check', '--repo', world.checkout, '--skilled-tree', world.tree], {
      env: { ...world.env, SKILLED_BOT_RUN_ID: 'x' },
      stdout,
      stderr,
      tty: false,
    });

    expect(exit).toBe(2);
    expect(stderr.text).toBe('bots: child-write-refused: setup runs no write inside a bot run\n');
    expect(stdout.text).toBe('');
    expect(snapshot(world.checkout)).toEqual(before);
    expect(pathsBelow(world.state)).toEqual(stateBefore);
  }, 120_000);

  it('stage one stops the run when a dependency is missing, before the runtime loads', async () => {
    const world = setupWorld();
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(
      ['setup', '--check', '--json', '--repo', world.checkout, '--skilled-tree', world.tree],
      {
        env: world.env,
        stdout,
        stderr,
        tty: false,
        bootstrap: {
          resolve: () => {
            throw new Error('not installed');
          },
        },
      },
    );

    expect(exit).toBe(1);
    // Stage one prints one document and stops, so the runtime's own step list never appears.
    const lines = stdout.text.trim().split('\n');
    expect(lines).toHaveLength(1);
    const doc = JSON.parse(lines[0]) as CheckDocument;
    expect(doc.steps.map((step) => step.id)).toEqual(['node', 'npm', 'deps']);
    expect(doc.scope).toBe('first-run');
    expect(doc.next).toBe('bots setup');
    expect(doc.steps.find((step) => step.id === 'deps')?.state).toBe('missing');
  }, 120_000);
});

describe('FS-09 the check document lists every step and names one next command', () => {
  it('a fresh repository reads every step and names bots setup', async () => {
    const world = setupWorld();
    const stateBefore = pathsBelow(world.state);
    const stdout = sink();
    const stderr = sink();

    const exit = await cli.runSetupVerb(
      ['setup', '--check', '--json', '--repo', world.checkout, '--skilled-tree', world.tree],
      { env: world.env, stdout, stderr, tty: false },
    );

    expect(exit).toBe(1);
    const doc = JSON.parse(stdout.text.trim()) as CheckDocument;
    expect(doc.version).toBe(1);
    expect(doc.scope).toBe('first-run');
    expect(doc.next).toBe('bots setup');
    expect(doc.steps.map((step) => step.id)).toEqual([
      'state',
      'config',
      'bot',
      'checker',
      'job:drain',
      'commit-trigger',
      'tool:cargo',
      'screen',
      'font',
      'channel:telegram',
      'channel:slack',
      'channel:signal',
      'channel:whatsapp',
    ]);
    for (const step of doc.steps) expect(Object.keys(step).sort()).toEqual(['by', 'detail', 'id', 'state']);
    // A check writes nothing, so the state root reads the same after it.
    expect(pathsBelow(world.state)).toEqual(stateBefore);
  }, 120_000);

  it('a held drain job reads found through the CLI job seam', async () => {
    const world = setupWorld();
    const stdout = sink();
    const stderr = sink();
    // The job seam is the only place a check learns a job exists, so a present drain job proves the
    // wrapper forwards it rather than reading launchd itself.
    const jobsFor = () => ({
      installed: () => false,
      present: (id: string) => id === 'drain',
      // A check reads only, so a call that would change a job fails the case instead of the host.
      install: () => {
        throw new Error('a check must not change a job');
      },
      enable: () => {
        throw new Error('a check must not change a job');
      },
      uninstall: () => {
        throw new Error('a check must not change a job');
      },
    });

    await cli.runSetupVerb(
      ['setup', '--check', '--json', '--repo', world.checkout, '--skilled-tree', world.tree],
      { env: world.env, stdout, stderr, tty: false, jobsFor },
    );

    const doc = JSON.parse(stdout.text.trim()) as CheckDocument;
    expect(doc.steps.find((step) => step.id === 'job:drain')).toMatchObject({
      state: 'done',
      detail: 'installed, not enabled',
    });
  }, 120_000);

  it('a full fake setup exits 0 and its check reads next null', async () => {
    const world = setupWorld();
    const installed = new Set<string>();
    const runs: string[][] = [];
    const jobs = {
      installed: (id: string): boolean => installed.has(id),
      install: () => ({ ok: true, value: null }),
      enable: (id: string) => {
        installed.add(id);
        return { ok: true, value: null };
      },
      uninstall: (id: string) => {
        installed.delete(id);
        return { ok: true, value: null };
      },
    };
    const host = {
      env: { PATH: tempDir('bots-bin-'), HOME: tempDir('bots-home-') },
      run: (argv: string[]) => {
        runs.push(argv);
        return { status: 0, stdout: '', stderr: '' };
      },
      now: () => new Date('2026-12-01T10:00:00Z'),
      sleep: async () => {},
      randomHex: (bytes: number) => '0'.repeat(bytes * 2),
      fetch: async () => {
        throw new Error('no network in tests');
      },
    };
    const checker = () => ({ exitCode: 0, lines: ['PASS: fake: checked'] });

    const stdout = sink();
    const stderr = sink();
    let asked = 0;
    // Every question is answered from the prompt the run last wrote, so a case
    // proves the shipped prompts rather than a script of its own.
    const readLine = (): string => {
      asked += 1;
      if (asked > 50) throw new Error('setup asked more than 50 questions');
      if (stderr.text.endsWith('Type yes to run them: ')) return 'yes';
      if (stderr.text.endsWith('yes, no or later [later]: ')) return 'no';
      return '';
    };

    const setupExit = await cli.runSetupVerb(['setup', '--repo', world.checkout, '--skilled-tree', world.tree], {
      env: world.env,
      stdout,
      stderr,
      tty: true,
      readLine,
      host,
      jobs,
      checker,
    });

    expect(setupExit, stderr.text).toBe(0);
    expect(stdout.text).toContain('bots: setup done; next:');
    // The fake host was never asked to run brew or cargo.
    expect(runs).toEqual([]);

    const checkStdout = sink();
    const checkStderr = sink();
    const checkExit = await cli.runSetupVerb(
      ['setup', '--check', '--json', '--repo', world.checkout, '--skilled-tree', world.tree],
      { env: world.env, stdout: checkStdout, stderr: checkStderr, tty: false, host, jobs, checker },
    );

    expect(checkExit, checkStderr.text).toBe(0);
    const doc = JSON.parse(checkStdout.text.trim()) as CheckDocument;
    expect(doc.next).toBeNull();
    for (const step of doc.steps) expect(['done', 'skipped', 'unavailable']).toContain(step.state);
  }, 120_000);
});

describe('FS-09 a record entry with no undo is refused by name', () => {
  // Each row is one CLI form and the exit it must reach, so a form that reads the record without
  // refusing it fails here rather than in a run that rewrites the file.
  const REFUSED: Array<[string[], boolean, number]> = [
    [['setup', '--check'], false, 4],
    [['setup'], true, 1],
    [['setup', '--remove'], true, 1],
  ];

  it.each(REFUSED)('%j refuses the record by name and writes nothing', async (argv, tty, exit) => {
    const world = setupWorld();
    // The record path is the one the CLI resolves, so the damaged file lands where the verb reads it.
    const config = readRepoConfig(world.checkout);
    if (!config.ok) throw new Error(config.reason);
    const stateRoot = userStateRoot(config.value, world.env);
    const resolved = firstRunIdentity({ checkoutRoot: world.checkout, env: world.env });
    if (!resolved.ok) throw new Error(resolved.reason);
    const recordPath = setupFile(stateRoot, resolved.value.identity);
    // An entry with no undo key is the shape a removal cannot read, so the reader refuses it by name.
    mkdirSync(dirname(recordPath), { recursive: true });
    writeFileSync(
      recordPath,
      '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null}}}}}',
    );

    const before = snapshot(world.checkout);
    const stateBefore = snapshot(world.state);
    const calls: string[] = [];
    const jobs = {
      installed: (id: string): boolean => {
        calls.push(`installed ${id}`);
        return false;
      },
      install: (id: string) => {
        calls.push(`install ${id}`);
        return { ok: true, value: null };
      },
      enable: (id: string) => {
        calls.push(`enable ${id}`);
        return { ok: true, value: null };
      },
      uninstall: (id: string) => {
        calls.push(`uninstall ${id}`);
        return { ok: true, value: null };
      },
    };
    const host = {
      env: { PATH: tempDir('bots-bin-'), HOME: tempDir('bots-home-') },
      run: () => ({ status: 0, stdout: '', stderr: '' }),
      now: () => new Date('2026-12-01T10:00:00Z'),
      sleep: async () => {},
      randomHex: (bytes: number) => '0'.repeat(bytes * 2),
      fetch: async () => {
        throw new Error('no network in tests');
      },
    };
    const stdout = sink();
    const stderr = sink();
    // A refused record stops the run before the first question, so any question fails the case.
    const readLine = (): string => {
      throw new Error('setup asked a question');
    };

    const exitCode = await cli.runSetupVerb([...argv, '--repo', world.checkout, '--skilled-tree', world.tree], {
      env: world.env,
      stdout,
      stderr,
      tty,
      readLine,
      host,
      jobs,
      checker: () => ({ exitCode: 0, lines: [] }),
    });

    expect(exitCode).toBe(exit);
    expect(stderr.text).toContain('setup-record-malformed');
    // A reader that threw on the damaged entry would print its own message instead of the reason.
    expect(stderr.text).not.toContain('Cannot read');
    expect(calls).toEqual([]);
    expect(snapshot(world.checkout)).toEqual(before);
    // The record lives under the state root, so an unchanged state snapshot proves it was not rewritten.
    expect(snapshot(world.state)).toEqual(stateBefore);
  }, 120_000);
});

describe('FS-03 a skilledTree the config step writes is the tree later steps use', () => {
  it('the build and the drain install use the main checkout in the same run', async () => {
    // A linked worktree names the main checkout in its .git file, so the config step writes that
    // path and every later step of the same run has to read it back.
    const main = tempRepo();
    const committed = spawnSync('git', [
      '-C',
      main,
      '-c',
      'user.name=t',
      '-c',
      'user.email=t@t',
      'commit',
      '-q',
      '--allow-empty',
      '-m',
      'init',
    ]);
    expect(committed.status).toBe(0);

    // Both trees hold a crate, so a step that read the wrong tree would still find a manifest.
    mkdirSync(join(main, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    writeFileSync(join(main, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'Cargo.toml'), '[package]\nname = "bots-tui"\n');

    const worktree = join(tempDir('bots-wt-'), 'wt');
    const added = spawnSync('git', ['-C', main, 'worktree', 'add', '-q', worktree, '-b', 'setup-tree-test']);
    expect(added.status).toBe(0);
    mkdirSync(join(worktree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    writeFileSync(join(worktree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'Cargo.toml'), '[package]\nname = "bots-tui"\n');

    // Git records real paths, so every expected path below is the real one.
    const realMain = realpathSync(main);
    const state = tempDir('bots-xdg-');
    const env = isolatedEnv(state);

    // A fake cargo on PATH keeps the tool step done, so the run reaches the build seam below.
    const bin = tempDir('bots-bin-');
    writeFileSync(join(bin, 'cargo'), '#!/bin/sh\nexit 0\n', { mode: 0o755 });

    const interactive: string[][] = [];
    const runInteractive = (argvIn: string[]): number => {
      interactive.push(argvIn);
      return 0;
    };
    // The tree is recorded with each call, so a job built for the wrong tree names it here.
    const jobCalls: string[] = [];
    const jobsFor = (tree: string) => ({
      installed: (id: string) => {
        jobCalls.push(`installed ${id} ${tree}`);
        return false;
      },
      present: () => false,
      install: (id: string) => {
        jobCalls.push(`install ${id} ${tree}`);
        return { ok: true, value: null };
      },
      enable: (id: string) => {
        jobCalls.push(`enable ${id} ${tree}`);
        return { ok: true, value: null };
      },
      uninstall: (id: string) => {
        jobCalls.push(`uninstall ${id} ${tree}`);
        return { ok: true, value: null };
      },
    });
    const host = {
      env: { PATH: bin, HOME: tempDir('bots-home-') },
      run: () => ({ status: 0, stdout: '', stderr: '' }),
      now: () => new Date('2026-12-01T10:00:00Z'),
      sleep: async () => {},
      randomHex: (bytes: number) => '0'.repeat(bytes * 2),
      fetch: async () => {
        throw new Error('no network in tests');
      },
    };
    const checker = () => ({ exitCode: 0, lines: ['PASS: fake: checked'] });

    const stdout = sink();
    const stderr = sink();
    let asked = 0;
    // Every question is answered from the prompt the run last wrote, so the case proves the
    // shipped prompts rather than a script of its own.
    const readLine = (): string => {
      asked += 1;
      if (asked > 50) throw new Error('setup asked more than 50 questions');
      if (stderr.text.endsWith('Type yes to run them: ')) return 'yes';
      if (stderr.text.endsWith('yes, no or later [later]: ')) return 'no';
      return '';
    };

    // No --skilled-tree, so the tree comes from the config this run writes and nothing else.
    const exit = await cli.runSetupVerb(['setup', '--repo', worktree], {
      env,
      stdout,
      stderr,
      tty: true,
      readLine,
      host,
      jobsFor,
      runInteractive,
      checker,
    });

    expect(exit, stderr.text).toBe(0);
    const written = JSON.parse(readFileSync(join(worktree, 'bots', 'config.json'), 'utf8')) as {
      skilledTree: string;
    };
    expect(realpathSync(written.skilledTree)).toBe(realMain);
    expect(interactive).toEqual([
      [
        join(bin, 'cargo'),
        'build',
        '--release',
        '--locked',
        '--manifest-path',
        join(realMain, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'Cargo.toml'),
      ],
    ]);
    expect(jobCalls).toContain(`install drain ${realMain}`);
    expect(jobCalls).toContain(`enable drain ${realMain}`);
    for (const call of jobCalls) expect(call.endsWith(` ${realMain}`)).toBe(true);
  }, 120_000);
});

describe('FS-11 the doctor routes reach bots setup and never run it', () => {
  it('the install checklist prints step 6 with a why line', () => {
    const lines = doctorFile('assets/doctor-install-presentation.txt').split('\n');
    const step = lines.indexOf('6) /doctor:bots --root <dir>   [class]');
    expect(step).toBeGreaterThanOrEqual(0);
    expect(lines[step + 1]?.startsWith('   Why: ')).toBe(true);
    expect(doctorFile('assets/doctor-install.yaml')).toContain('6) /doctor:bots --root <dir>');
  });

  it('the bots route runs the setup check leg read-only', () => {
    const manifest = parseYaml(doctorFile('_routes.yaml')) as { routes: DoctorRoute[] };
    const bots = manifest.routes.filter((route) => route.command === '/doctor:bots');
    expect(bots).toHaveLength(1);
    const [route] = bots;
    expect(route.mutating).toBe('read-only');
    const legs = (route.script_invocations ?? []).filter((leg) => leg.includes('bots.cjs setup --check --json'));
    expect(legs).toHaveLength(1);
  });

  it('the bots presentation names the setup command', () => {
    expect(doctorFile('assets/doctor-bots-presentation.txt')).toContain('node .skilled/bin/bots.cjs setup');
  });

  it('no doctor route or bots workflow runs setup in a writing form', () => {
    const manifest = parseYaml(doctorFile('_routes.yaml')) as { routes: DoctorRoute[] };
    const legs = manifest.routes.flatMap((route) =>
      (route.script_invocations ?? []).filter((leg) => leg.includes('bots.cjs setup')),
    );
    expect(legs.length).toBeGreaterThanOrEqual(1);
    for (const leg of legs) {
      expect(leg).toContain('bots.cjs setup --check');
    }
    // A workflow may name the command for the operator but may only run its --check form.
    const runs = /\brun node \.skilled\/bin\/bots\.cjs setup(?! --check)/i;
    for (const file of BOTS_WORKFLOWS) {
      const text = doctorFile(file);
      expect(text.match(runs), file).toBeNull();
      expect(text, file).toContain('bots.cjs setup --check --json');
    }
  });
});
