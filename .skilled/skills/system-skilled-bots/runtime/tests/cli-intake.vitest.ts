// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Intake Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// bots intake listen: the loopback webhook listener, the vault secret it
// reads and the bar that keeps it out of a bot run.

import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { INTAKE_PROVIDERS } from '../lib/event-adapters.js';
import { DEFAULT_INTAKE_PORT } from '../lib/event-intake.js';
import { installSchedule } from '../lib/installer.js';
import { setSecret } from '../lib/secrets.js';
import { installFile } from '../lib/state-root.js';
import { CHANNEL_BOTS_CLI, runBots, temporaryStateRoot } from './channel-support.js';
import { cleanupTemp, tempDir, tempSkilledTree } from './support.js';

import type { InstallerSeams } from '../lib/installer.js';

/**
 * The intake verb body, loaded once from the CLI.
 *
 * A spawned CLI cannot be handed a signal or a port, so the listener cases
 * call this in process with a stream that collects what the verb printed.
 */
const {
  runIntakeVerb,
  DEFAULT_INTAKE_PORT: CLI_INTAKE_PORT,
  INTAKE_PROVIDERS: CLI_INTAKE_PROVIDERS,
  parseArgs,
} = createRequire(import.meta.url)(CHANNEL_BOTS_CLI) as {
  runIntakeVerb: (
    argv: string[],
    io: {
      env: NodeJS.ProcessEnv;
      stderr: { write(text: string): void };
      signal: AbortSignal;
      port: number;
      fetch?: (url: string, init: unknown) => Promise<unknown>;
      setTimer?: (run: () => void, ms: number) => unknown;
    },
  ) => Promise<number>;
  DEFAULT_INTAKE_PORT: number;
  INTAKE_PROVIDERS: string[];
  parseArgs: (argv: string[]) => Record<string, unknown>;
};

afterEach(cleanupTemp);

/** The port the listener printed, waiting up to twenty seconds for the line. */
async function listeningPort(read: () => string): Promise<number> {
  const deadline = Date.now() + 20_000;
  for (;;) {
    const match = /bots: intake clickup listening on 127\.0\.0\.1:(\d+)/.exec(read());
    if (match !== null) return Number(match[1]);
    if (Date.now() > deadline) throw new Error(`no listening line in: ${read()}`);
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

/**
 * Give a checkout the runner and the installed runtime an install preflight
 * looks for.
 *
 * The preflight resolves the runner from the checkout and refuses when the
 * runtime beside it holds no dependencies, so both are written before any
 * install runs.
 */
function addRunnerTree(checkoutRoot: string): void {
  mkdirSync(join(checkoutRoot, '.skilled', 'bin'), { recursive: true });
  writeFileSync(join(checkoutRoot, '.skilled', 'bin', 'bots.cjs'), '// runner stand-in\n');
  const tsx = join(checkoutRoot, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'node_modules', 'tsx');
  mkdirSync(tsx, { recursive: true });
  writeFileSync(join(tsx, 'package.json'), '{}');
}

describe('WF-09 bots intake listen', () => {
  it('repeats the runtime\'s default port and providers, which the parser checks before the runtime loads', () => {
    // A foreground listen with no --port binds the CLI's copy, so it must equal the runtime's default.
    expect(CLI_INTAKE_PORT).toBe(DEFAULT_INTAKE_PORT);
    expect(CLI_INTAKE_PROVIDERS).toEqual([...INTAKE_PROVIDERS]);
  });

  it('parses the argument vector the installed job runs, port included, as the intake verb', () => {
    // The installed job's plist runs this vector, so the CLI must read it as the intake verb with both paths.
    const parsed = parseArgs(['intake', 'listen', 'clickup', '--port', '47901', '--repo', '/tmp/checkout', '--skilled-tree', '/tmp/tree']);
    expect(parsed.error).toBeUndefined();
    expect(parsed).toMatchObject({ verb: 'intake', args: ['listen', 'clickup'], options: { port: '47901', repo: '/tmp/checkout', 'skilled-tree': '/tmp/tree' } });
  });

  it('refuses every form inside a bot run before its own argument checks', () => {
    const world = temporaryStateRoot();
    const forms = [
      ['intake', 'listen', 'clickup'],
      ['intake', 'listen'],
      ['intake', 'listen', '--bogus'],
    ];
    for (const args of forms) {
      const run = spawnSync(process.execPath, [CHANNEL_BOTS_CLI, ...args], {
        cwd: world.checkoutRoot,
        env: { ...world.env, SKILLED_BOT_RUN_ID: 'x' },
        encoding: 'utf8',
        timeout: 60_000,
      });
      expect(run.status).toBe(2);
      expect(run.stderr.split('\n')[0]).toBe('bots: child-write-refused: intake runs no write inside a bot run');
    }
  });

  it('refuses a wrong action, a missing or unknown provider and a bad port as usage', () => {
    const world = temporaryStateRoot();
    const cases: Array<[string[], string]> = [
      [['intake', 'serve', 'clickup'], 'bots: intake needs listen'],
      [['intake', 'listen'], 'bots: intake listen needs a provider: clickup, github, linear'],
      [['intake', 'listen', 'gitlab'], 'bots: intake listen takes clickup, github, linear'],
      [['intake', 'listen', 'clickup', '--port', '0'], 'bots: --port takes a port from 1 to 65535'],
    ];
    for (const [args, line] of cases) {
      const run = runBots(world, args);
      expect(run.status).toBe(2);
      expect(run.stderr).toContain(line);
    }
  });

  it('refuses a schedule port out of range or on an id that is not an intake', () => {
    // These refusals run before the runtime loads, so no scheduler is reached.
    const world = temporaryStateRoot();
    for (const value of ['80', '1023', '65536', 'abc']) {
      const run = runBots(world, ['schedule', 'install', 'intake:clickup', '--port', value]);
      expect(run.status).toBe(2);
      expect(run.stderr).toContain('bots: intake-port-invalid: --port takes a whole number from 1024 to 65535');
    }
    const misplaced: string[][] = [
      ['schedule', 'install', 'drain', '--port', '47901'],
      ['schedule', 'uninstall', 'intake:clickup', '--port', '47901'],
    ];
    for (const args of misplaced) {
      const run = runBots(world, args);
      expect(run.status).toBe(2);
      expect(run.stderr).toContain('bots: intake-port-invalid: --port is taken only by schedule install intake:<provider>');
    }
  });

  it("hands --port to the installer and exits 4 when another repository's intake job holds it", () => {
    const world = temporaryStateRoot();
    addRunnerTree(world.checkoutRoot);
    const skilledTree = tempSkilledTree(true);

    // Two other repositories hold a port: one the typed 47904, one the default 47800, so a CLI that
    // dropped --port is refused as well.
    const github = installFile(world.stateRoot, 'other/repo', 'intake.github');
    mkdirSync(dirname(github), { recursive: true });
    writeFileSync(github, JSON.stringify({ schemaVersion: 1, agent: 'intake', botId: 'intake:github', identity: 'other/repo', port: 47904 }));
    const linear = installFile(world.stateRoot, 'third/repo', 'intake.linear');
    mkdirSync(dirname(linear), { recursive: true });
    writeFileSync(linear, JSON.stringify({ schemaVersion: 1, agent: 'intake', botId: 'intake:linear', identity: 'third/repo' }));

    // The guard: the in-process installer, on fake seams, must refuse both a typed 47904 and no port
    // on this world before the CLI is spawned, so the CLI can never reach a scheduler.
    const seams: Partial<InstallerSeams> = {
      agentsDir: tempDir('bots-agents-'),
      accountHome: tempDir('bots-account-'),
      domain: 'gui/501',
      launchctl: () => {
        throw new Error('the guard reached a scheduler');
      },
      plutil: () => {
        throw new Error('the guard reached plutil');
      },
      checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
    };
    const input = { checkoutRoot: world.checkoutRoot, skilledTree, botId: 'intake:clickup', env: world.env, seams };
    const typed = installSchedule({ ...input, port: 47904 });
    expect(typed).toMatchObject({ ok: false, reason: 'intake-port-taken' });
    const bare = installSchedule(input);
    expect(bare).toMatchObject({ ok: false, reason: 'intake-port-taken' });

    const run = runBots(world, ['schedule', 'install', 'intake:clickup', '--port', '47904', '--skilled-tree', skilledTree]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain('bots: intake-port-taken');
    expect(run.stderr).toContain('other/repo intake:github');
  }, 120_000);

  it('listens on loopback under the default secret name and stops when aborted', async () => {
    const world = temporaryStateRoot();
    const VALUE = 'planted-cli-secret-5e2a';
    const stored = setSecret({ stateRoot: world.stateRoot, identity: world.identity, name: 'clickup-webhook', value: VALUE, store: 'file', setBy: null });
    expect(stored.ok).toBe(true);

    let stderr = '';
    const controller = new AbortController();
    const run = runIntakeVerb(['intake', 'listen', 'clickup', '--repo', world.checkoutRoot], {
      env: world.env,
      stderr: {
        write: (text: string) => {
          stderr += text;
        },
      },
      signal: controller.signal,
      port: 0,
    });

    const port = await listeningPort(() => stderr);
    const health = await fetch(`http://127.0.0.1:${port}/healthz`);
    expect(health.status).toBe(200);
    expect(await health.json()).toEqual({ ok: true });

    controller.abort();
    expect(await run).toBe(0);
    expect(stderr).not.toContain(VALUE);
  }, 120_000);

  it('reads the secret --secret names', async () => {
    const world = temporaryStateRoot();
    const stored = setSecret({ stateRoot: world.stateRoot, identity: world.identity, name: 'review-hook', value: 'planted-cli-secret-7b31', store: 'file', setBy: null });
    expect(stored.ok).toBe(true);

    let stderr = '';
    const controller = new AbortController();
    const run = runIntakeVerb(['intake', 'listen', 'clickup', '--repo', world.checkoutRoot, '--secret', 'review-hook'], {
      env: world.env,
      stderr: {
        write: (text: string) => {
          stderr += text;
        },
      },
      signal: controller.signal,
      port: 0,
    });

    await listeningPort(() => stderr);
    controller.abort();
    expect(await run).toBe(0);
  }, 120_000);

  it('refuses a secret the vault does not hold and binds nothing', async () => {
    const world = temporaryStateRoot();

    let stderr = '';
    const controller = new AbortController();
    const run = runIntakeVerb(['intake', 'listen', 'clickup', '--repo', world.checkoutRoot], {
      env: world.env,
      stderr: {
        write: (text: string) => {
          stderr += text;
        },
      },
      signal: controller.signal,
      port: 0,
    });

    expect(await run).toBe(4);
    expect(stderr).toContain('bots: secret-unknown');
    expect(stderr).not.toContain('listening on');
  }, 120_000);
});

// The team a clickup intake polls is the operator's to name, and only the two forms that
// reach a clickup poll take it. Every refusal here runs before the runtime loads.
describe('WF-17 the CLI takes the team the clickup intake polls', () => {
  it('parses --team on the clickup install and listen forms', () => {
    expect(parseArgs(['schedule', 'install', 'intake:clickup', '--team', '9001'])).toMatchObject({ verb: 'schedule', id: 'intake:clickup', options: { team: '9001' } });
    expect(parseArgs(['intake', 'listen', 'clickup', '--team', '9001'])).toMatchObject({ verb: 'intake', args: ['listen', 'clickup'], options: { team: '9001' } });
  });

  it('refuses --team on any other id, on another provider and when it is not digits', () => {
    const world = temporaryStateRoot();
    const cases: Array<[string[], string]> = [
      [['schedule', 'install', 'intake:linear', '--team', '9001'], 'bots: intake-poll-team-invalid: --team is taken only by schedule install intake:clickup'],
      [['schedule', 'install', 'drain', '--team', '9001'], 'bots: intake-poll-team-invalid: --team is taken only by schedule install intake:clickup'],
      [['schedule', 'uninstall', 'intake:clickup', '--team', '9001'], 'bots: intake-poll-team-invalid: --team is taken only by schedule install intake:clickup'],
      [['schedule', 'install', 'intake:clickup', '--team', '12ab'], 'bots: intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits'],
      [['intake', 'listen', 'linear', '--team', '9001'], 'bots: intake-poll-team-invalid: --team is taken only by intake listen clickup'],
      [['intake', 'listen', 'clickup', '--team', 'x'], 'bots: intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits'],
    ];
    for (const [args, line] of cases) {
      const run = runBots(world, args);
      expect(run.status).toBe(2);
      expect(run.stderr).toContain(line);
    }
  });

  it('arms the poll beside the listener when the team is named, and never calls the fetch before a slot', async () => {
    const world = temporaryStateRoot();
    const stored = setSecret({ stateRoot: world.stateRoot, identity: world.identity, name: 'clickup-webhook', value: 'planted-cli-secret-9a1c', store: 'file', setBy: null });
    expect(stored.ok).toBe(true);

    let stderr = '';
    const controller = new AbortController();
    const timers: number[] = [];
    const fetched: string[] = [];
    const run = runIntakeVerb(['intake', 'listen', 'clickup', '--team', '9001', '--repo', world.checkoutRoot], {
      env: world.env,
      stderr: {
        write: (text: string) => {
          stderr += text;
        },
      },
      signal: controller.signal,
      port: 0,
      fetch: async (url: string) => {
        fetched.push(url);
        throw new Error('no network in tests');
      },
      setTimer: (_run: () => void, ms: number) => {
        timers.push(ms);
        return timers.length;
      },
    });

    await listeningPort(() => stderr);
    await vi.waitFor(() => expect(stderr).toContain("bots: intake clickup polls team 9001 on each bot's poll start"));
    controller.abort();
    expect(await run).toBe(0);
    expect(timers).toHaveLength(1);
    expect(fetched).toEqual([]);
  }, 60_000);
});
