// ───────────────────────────────────────────────────────────────────
// MODULE: Installer Tests
// ───────────────────────────────────────────────────────────────────
//
// Every case runs against a temp agents folder and an in-memory stand-in for
// the scheduler that records each call, so no test reaches the real
// scheduler or the real per-user agents folder. plutil is the real one, run
// only on files in temp folders, so lint and read-back are real.

import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { osActor, PINNED_OPERATOR_ENV } from '../lib/actor.js';
import { installerJobs, setupChannel } from '../lib/channel-setup.js';
import { buildBotLabel, buildDaemonLabel, buildDrainLabel, buildIntakeLabel, buildListenLabel, buildTunnelLabel, parseLabel } from '../lib/label.js';
import {
  accountHome,
  checkInstalls,
  checkInstallsFor,
  DRAIN_BACKOFF_BASE_SECONDS,
  DRAIN_ID,
  DRAIN_THROTTLE_SECONDS,
  defaultSeams,
  detectSkilledTree,
  disableSchedule,
  enableSchedule,
  IDENTITY_CHANGED,
  installSchedule,
  JOB_ENV_DIVERGES,
  jobEnv,
  LAUNCHD_PATH,
  launchdJobEnv,
  LISTEN_THROTTLE_SECONDS,
  NEXT_FIRE_UNKNOWN,
  readDrainBackoff,
  STATE_HOME_CHANGED,
  readInstallRecord,
  resolveSkilledTree,
  scheduledDrain,
  scheduledRunEnv,
  SERVICE_THROTTLE_SECONDS,
  uninstallSchedule,
} from '../lib/installer.js';
import { PINNED_IDENTITY_ENV } from '../lib/identity.js';
import { FULL_ACCESS_ENV, renderBotPlist, renderIntakePlist, SCHEDULED_FIRE_ENV } from '../lib/plist-render.js';
import { lineageCommandBuilder } from '../lib/dispatch.js';
import { drainQueue } from '../lib/request-drain.js';
import { resolveBotContext } from '../lib/runner.js';
import { readSwitch, setSwitch } from '../lib/switches.js';
import { enqueueFromCheckout } from '../lib/request-queue.js';
import { defaultRepoConfig } from '../lib/repo-config.js';
import { checkRunFolder, drainBackoffFile, identityStatePaths, installFile, PINNED_STATE_ROOT_ENV, runRoot, userStateRoot, writeStateFile } from '../lib/state-root.js';
import { entries, queueOf } from './queue-support.js';
import { approveBots, botWorld, BOTS_CLI, filesUnder } from './runner-support.js';
import { cleanupTemp, isolatedEnv, tempDir, tempRepo, tempSkilledTree, writeConfig } from './support.js';

import type { SpawnSyncReturns } from 'node:child_process';

import type { ChannelSetupOptions, SetupJobs } from '../lib/channel-setup.js';
import type { ConfiguredChannel } from '../lib/channel.js';
import type { CommandResult, InstallerSeams, InstallInput, TunnelSpec } from '../lib/installer.js';
import type { DrainInput } from '../lib/request-drain.js';

afterEach(cleanupTemp);

const IDENTITY = 'acme/tool';
const DOMAIN = 'gui/501';

// Every CLI a test starts loads this, so launchctl is answered and logged and never reaches the scheduler.
const INTERCEPT = resolve(import.meta.dirname, 'fixtures', 'launchctl-intercept.cjs');

// ───────────────────────────────────────────────────────────────────
// FAKE SCHEDULER
// ───────────────────────────────────────────────────────────────────

/** An in-memory scheduler: what is loaded, what is disabled, and every call in order. */
class FakeScheduler {
  loaded = new Set<string>();
  disabled = new Map<string, boolean>();
  calls: string[][] = [];
  /** Verbs forced to fail with a status. */
  failures = new Map<string, number>();
  /** Whether bootstrap loads a disabled label anyway. */
  loadsDisabled = false;

  launchctl = (args: string[]): CommandResult => {
    this.calls.push(['launchctl', ...args]);
    const [verb = '', target = '', path = ''] = args;
    const forced = this.failures.get(verb);
    if (forced !== undefined) return { status: forced, stdout: '', stderr: `forced ${verb} failure` };
    const label = target.split('/').slice(2).join('/');
    switch (verb) {
      case 'print-disabled': {
        const lines = [...this.disabled].map(([name, off]) => `\t"${name}" => ${off ? 'disabled' : 'enabled'}`);
        return { status: 0, stdout: `disabled services = {\n${lines.join('\n')}\n}\n`, stderr: '' };
      }
      case 'print':
        return this.loaded.has(label) ? { status: 0, stdout: `${label} = { state = waiting }`, stderr: '' } : { status: 113, stdout: '', stderr: 'Could not find service' };
      case 'bootout':
        if (!this.loaded.delete(label)) return { status: 3, stdout: '', stderr: 'No such process' };
        return { status: 0, stdout: '', stderr: '' };
      case 'bootstrap': {
        const name = path.split('/').at(-1)?.replace(/\.plist$/, '') ?? '';
        if (this.disabled.get(name) === true && !this.loadsDisabled) return { status: 5, stdout: '', stderr: 'Bootstrap failed: 5: Input/output error' };
        this.loaded.add(name);
        return { status: 0, stdout: '', stderr: '' };
      }
      case 'enable':
        this.disabled.set(label, false);
        return { status: 0, stdout: '', stderr: '' };
      case 'disable':
        this.disabled.set(label, true);
        return { status: 0, stdout: '', stderr: '' };
      default:
        return { status: 64, stdout: '', stderr: `unknown verb ${verb}` };
    }
  };

  verbs(): string[] {
    return this.calls.filter((call) => call[0] === 'launchctl').map((call) => call[1] as string);
  }
}

function realPlutil(calls: string[][]): (args: string[]) => CommandResult {
  return (args) => {
    calls.push(['plutil', ...args]);
    const run = spawnSync('/usr/bin/plutil', args, { encoding: 'utf8' });
    return { status: run.status, stdout: run.stdout, stderr: run.stderr };
  };
}

// ───────────────────────────────────────────────────────────────────
// WORLDS
// ───────────────────────────────────────────────────────────────────

function cronBot(id: string, expression = '*/15 * * * *', runtime = 'cli-codex', extra: string[] = []): string {
  return ['---', `id: ${id}`, `trigger: {kind: cron, expression: "${expression}"}`, `runtime: {kind: ${runtime}}`, 'isolation: shared', ...extra, '---', 'Count the open notes.', ''].join('\n');
}

/** A folder holding `.skilled/bin/bots.cjs` and an installed runtime, as a real tree would. */
function makeRunnerTree(root: string): string {
  mkdirSync(join(root, '.skilled', 'bin'), { recursive: true });
  writeFileSync(join(root, '.skilled', 'bin', 'bots.cjs'), '// stand-in runner\n');
  const tsx = join(root, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'node_modules', 'tsx');
  mkdirSync(tsx, { recursive: true });
  writeFileSync(join(tsx, 'package.json'), '{}');
  return root;
}

interface InstallWorld {
  checkoutRoot: string;
  skilledTree: string;
  agentsDir: string;
  stateRoot: string;
  env: NodeJS.ProcessEnv;
  scheduler: FakeScheduler;
  plutilCalls: string[][];
  seams: Partial<InstallerSeams>;
  input(botId?: string, extra?: Partial<InstallInput>): InstallInput;
}

function installWorld(options: { identity?: string | null; agentsDir?: string; stateHome?: string; checkoutRoot?: string } = {}): InstallWorld {
  const checkoutRoot = options.checkoutRoot ?? tempRepo();
  writeConfig(checkoutRoot, options.identity === null ? {} : { identity: options.identity ?? IDENTITY });
  mkdirSync(join(checkoutRoot, 'bots', 'digest'), { recursive: true });
  writeFileSync(join(checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest'));
  if (!existsSync(join(checkoutRoot, '.skilled'))) makeRunnerTree(checkoutRoot);
  const skilledTree = tempSkilledTree(true);
  const agentsDir = options.agentsDir ?? tempDir('bots-agents-');
  const stateHome = options.stateHome ?? tempDir('bots-state-');
  const env = isolatedEnv(stateHome);
  const scheduler = new FakeScheduler();
  const plutilCalls: string[][] = [];
  const seams: Partial<InstallerSeams> = {
    agentsDir,
    accountHome: tempDir('bots-account-'),
    domain: DOMAIN,
    launchctl: scheduler.launchctl,
    plutil: realPlutil(plutilCalls),
    checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
  };
  return {
    checkoutRoot,
    skilledTree,
    agentsDir,
    stateRoot: userStateRoot(defaultRepoConfig(), env),
    env,
    scheduler,
    plutilCalls,
    seams,
    input: (botId = 'digest', extra = {}) => ({ checkoutRoot, skilledTree, botId, env, seams, ...extra }),
  };
}

/** A content hash of every file under a folder, so "unchanged" means byte-identical. */
function folderHash(root: string): string {
  const hash = createHash('sha256');
  for (const file of filesUnder(root).sort()) hash.update(file).update(readFileSync(file));
  return hash.digest('hex');
}

function labelOf(identity: string, botId: string): string {
  const built = buildBotLabel(identity, botId, 0);
  if (!built.ok) throw new Error(built.reason);
  return built.value;
}

function mustInstall(world: InstallWorld, botId = 'digest', extra: Partial<InstallInput> = {}) {
  const result = installSchedule(world.input(botId, extra));
  if (!result.ok) throw new Error(`${result.reason}: ${result.detail ?? ''}`);
  return result.value;
}

function plistJson(path: string): Record<string, unknown> {
  const run = spawnSync('/usr/bin/plutil', ['-convert', 'json', '-o', '-', path], { encoding: 'utf8' });
  return JSON.parse(run.stdout) as Record<string, unknown>;
}

/**
 * Start a job file's program as launchd would: under the built job
 * environment and nothing else, the account home being a temp folder, with
 * launchctl intercepted.
 */
function fireJob(plistPath: string, home: string): SpawnSyncReturns<string> {
  const job = plistJson(plistPath);
  const [program, ...args] = job.ProgramArguments as string[];
  const env = {
    ...launchdJobEnv({ accountHome: home, environmentVariables: (job.EnvironmentVariables as Record<string, string> | undefined) ?? null }),
    BOTS_TEST_LAUNCHCTL_LOG: join(tempDir('bots-launchctl-log-'), 'calls.jsonl'),
    BOTS_TEST_ACCOUNT_HOME: home,
  };
  return spawnSync(program as string, ['--require', INTERCEPT, ...args], { cwd: job.WorkingDirectory as string, env, encoding: 'utf8', timeout: 60_000 });
}

// ───────────────────────────────────────────────────────────────────
// TRANSACTION
// ───────────────────────────────────────────────────────────────────

describe('install transaction', () => {
  it('runs lint, bootout, move, bootstrap and print in order and reads the schedule back', () => {
    const world = installWorld();
    const treesBefore = [folderHash(world.checkoutRoot), folderHash(world.skilledTree)];
    mustInstall(world);
    const enabled = enableSchedule(world.input());
    expect(enabled.ok).toBe(true);
    world.scheduler.calls = [];
    world.plutilCalls.length = 0;

    const report = mustInstall(world);
    expect(report.steps.map((step) => step.step)).toEqual(['render', 'lint', 'bootout', 'move', 'bootstrap', 'print', 'read-back']);
    const order = [...world.plutilCalls.filter((call) => call[1] === '-lint').map(() => 'lint'), ...world.scheduler.verbs().filter((verb) => verb !== 'print-disabled')];
    expect(order).toEqual(['lint', 'print', 'bootout', 'bootstrap', 'print']);
    expect(report.loaded).toBe(true);
    expect(report.hold).toBeNull();
    expect(report.nextFire).toBe(NEXT_FIRE_UNKNOWN);
    expect(world.scheduler.verbs()).not.toContain('load');

    const job = plistJson(report.plistPaths[0] as string);
    expect(job.Label).toBe(labelOf(IDENTITY, 'digest'));
    const args = job.ProgramArguments as string[];
    expect(args[0]).toBe(process.execPath);
    expect(args.slice(2)).toEqual(['run', 'digest', '--schedule-index', '0', '--repo', report.record.checkoutRoot, '--skilled-tree', report.record.skilledTree]);
    for (const path of [args[0], args[1], args[7], args[9], job.WorkingDirectory, job.StandardOutPath] as string[]) {
      expect(path.startsWith('/')).toBe(true);
    }
    expect(readFileSync(report.plistPaths[0] as string, 'utf8')).not.toMatch(/~|\$HOME/);
    // The job's whole environment is the shell's state home, the pinned state root, identity and operator plus the fire marker.
    const operator = osActor();
    expect(job.EnvironmentVariables).toEqual({
      XDG_STATE_HOME: world.env.XDG_STATE_HOME,
      [PINNED_STATE_ROOT_ENV]: world.stateRoot,
      [PINNED_IDENTITY_ENV]: IDENTITY,
      ...(operator === null ? {} : { [PINNED_OPERATOR_ENV]: operator }),
      [SCHEDULED_FIRE_ENV]: '1',
    });
    expect((job.StartCalendarInterval as unknown[]).length).toBe(4);
    // The installer writes only to the agents folder and the state root, never into a checkout or a Skilled tree.
    expect([folderHash(world.checkoutRoot), folderHash(world.skilledTree)]).toEqual(treesBefore);
  });

  it('leaves the old job file and the loaded job untouched when lint fails', () => {
    const world = installWorld();
    mustInstall(world);
    expect(enableSchedule(world.input()).ok).toBe(true);
    const before = folderHash(world.agentsDir);
    const loadedBefore = [...world.scheduler.loaded];
    world.scheduler.calls = [];

    const failing = installSchedule(world.input('digest', { seams: { ...world.seams, plutil: (args) => (args[0] === '-lint' ? { status: 1, stdout: '', stderr: 'bad plist' } : realPlutil([])(args)) } }));
    expect(failing).toMatchObject({ ok: false, reason: 'install-step-failed' });
    expect(!failing.ok && failing.detail).toContain('lint exited 1: nothing changed');
    expect(folderHash(world.agentsDir)).toBe(before);
    expect([...world.scheduler.loaded]).toEqual(loadedBefore);
    expect(world.scheduler.verbs()).toEqual([]);
  });

  it('reports a read-back mismatch instead of claiming the install', () => {
    const world = installWorld();
    const tampered = installSchedule(world.input('digest', {
      seams: {
        ...world.seams,
        plutil: (args) => (args[0] === '-convert' ? { status: 0, stdout: JSON.stringify({ StartInterval: 60 }), stderr: '' } : realPlutil([])(args)),
      },
    }));
    expect(tampered).toMatchObject({
      ok: false,
      reason: 'install-step-failed',
      detail:
        'read-back: the installed schedule differs from the translator output: the job file is in place, the job is held disabled and not loaded (first-install), and no install record was written',
    });
  });
});

// ───────────────────────────────────────────────────────────────────
// DISABLED DEFAULT AND KILL SWITCH
// ───────────────────────────────────────────────────────────────────

describe('disabled default', () => {
  it('holds a first install disabled and lets a reinstall before enable through', () => {
    const world = installWorld();
    const label = labelOf(IDENTITY, 'digest');
    const first = mustInstall(world);
    expect(first.hold).toBe('first-install');
    expect(first.loaded).toBe(false);
    expect(world.scheduler.disabled.get(label)).toBe(true);
    expect(world.scheduler.loaded.has(label)).toBe(false);
    // The hold is set before the job file is moved into place.
    const verbs = world.scheduler.verbs();
    expect(verbs.indexOf('disable')).toBeLessThan(verbs.indexOf('bootstrap'));

    const again = installSchedule(world.input());
    expect(again.ok).toBe(true);
    expect(again.ok && again.value.hold).toBe('first-install');
    expect(world.scheduler.loaded.has(label)).toBe(false);
  });

  it('holds a bot that gains a cron trigger after a grant-only install', () => {
    const world = installWorld();
    mkdirSync(join(world.checkoutRoot, 'bots', 'by-hand'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'by-hand', 'BOT.md'), ['---', 'id: by-hand', 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Body.', ''].join('\n'));
    const granted = mustInstall(world, 'by-hand', { fullAccess: true });
    expect(granted.record.labels).toEqual([]);
    expect(granted.hold).toBeNull();

    writeFileSync(join(world.checkoutRoot, 'bots', 'by-hand', 'BOT.md'), cronBot('by-hand'));
    const report = mustInstall(world, 'by-hand');
    expect(report.hold).toBe('first-install');
    expect(report.steps.map((step) => step.step)).toContain('disable');
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'by-hand')?.hold).toBe('first-install');
  });

  it('boots a held label out again when the host loads it anyway', () => {
    const world = installWorld();
    world.scheduler.loadsDisabled = true;
    const report = mustInstall(world);
    expect(report.loaded).toBe(false);
    expect(world.scheduler.loaded.size).toBe(0);
  });

  it('enables on request and rechecks the bot first', () => {
    const world = installWorld();
    mustInstall(world);
    const label = labelOf(IDENTITY, 'digest');
    const refused = enableSchedule(world.input('digest', { seams: { ...world.seams, checker: () => ({ exitCode: 1, lines: ['FAIL: x: broken'] }) } }));
    expect(refused).toMatchObject({ ok: false, reason: 'checker-failed' });
    expect(world.scheduler.loaded.has(label)).toBe(false);

    const enabled = enableSchedule(world.input());
    expect(enabled.ok).toBe(true);
    expect(world.scheduler.disabled.get(label)).toBe(false);
    expect(world.scheduler.loaded.has(label)).toBe(true);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.hold).toBeNull();
  });

  it('stops a reinstall at a kill switch and changes nothing', () => {
    const world = installWorld();
    mustInstall(world);
    expect(enableSchedule(world.input()).ok).toBe(true);
    expect(disableSchedule(world.input()).ok).toBe(true);
    const label = labelOf(IDENTITY, 'digest');
    expect(world.scheduler.loaded.has(label)).toBe(false);
    const before = folderHash(world.agentsDir);
    world.scheduler.calls = [];

    const stopped = installSchedule(world.input());
    expect(stopped).toMatchObject({ ok: false, reason: 'label-kill-switch' });
    expect(!stopped.ok && stopped.detail).toContain('bots enable digest');
    expect(folderHash(world.agentsDir)).toBe(before);
    expect(world.scheduler.verbs()).toEqual(['print-disabled']);
    expect(world.scheduler.disabled.get(label)).toBe(true);
  });
});

// ───────────────────────────────────────────────────────────────────
// PREFLIGHT
// ───────────────────────────────────────────────────────────────────

describe('preflight', () => {
  function expectRefusal(world: InstallWorld, input: InstallInput, reason: string): void {
    const before = folderHash(world.agentsDir);
    const result = installSchedule(input);
    expect(result).toMatchObject({ ok: false, reason });
    expect(folderHash(world.agentsDir)).toBe(before);
    expect(readdirSync(world.agentsDir)).toEqual([]);
    expect(world.scheduler.calls).toEqual([]);
  }

  it('refuses an unresolvable runner', () => {
    const world = installWorld();
    rmSync(join(world.checkoutRoot, '.skilled'), { recursive: true, force: true });
    expectRefusal(world, world.input(), 'runner-unresolved');
  });

  it('refuses unreadable switches', () => {
    const world = installWorld();
    const switches = identityStatePaths(world.stateRoot, IDENTITY).switches;
    mkdirSync(switches, { recursive: true });
    chmodSync(switches, 0o000);
    try {
      expectRefusal(world, world.input(), 'switches-unreadable');
    } finally {
      chmodSync(switches, 0o700);
    }
  });

  it('refuses while identity is unknown, before any state is written', () => {
    const world = installWorld({ identity: null });
    expectRefusal(world, world.input(), 'identity-unknown');
    expect(existsSync(world.stateRoot)).toBe(false);
  });

  it('refuses a shell identity that differs from the repository before writing', () => {
    const world = installWorld();
    const env = {
      ...world.env,
      [PINNED_STATE_ROOT_ENV]: world.stateRoot,
      [PINNED_IDENTITY_ENV]: 'elsewhere/tool',
    };
    const result = installSchedule(world.input('digest', { env }));
    expect(result).toEqual({
      ok: false,
      reason: 'identity-mismatch',
      detail: 'SKILLED_BOTS_IDENTITY is elsewhere/tool but this repository is acme/tool; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json',
    });
    expect(existsSync(world.stateRoot)).toBe(false);
    expect(readdirSync(world.agentsDir)).toEqual([]);
    expect(world.scheduler.calls).toEqual([]);
  });

  it('allows an install when the shell identity matches the repository', () => {
    const world = installWorld();
    const env = { ...world.env, [PINNED_IDENTITY_ENV]: IDENTITY };
    const result = installSchedule(world.input('digest', { env }));
    expect(result.ok).toBe(true);
    expect(world.scheduler.calls.length).toBeGreaterThan(0);
  });

  it('refuses a definition the real checker fails', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-nothing'));
    const { checker: _stub, ...realChecker } = world.seams;
    expectRefusal(world, world.input('digest', { seams: realChecker }), 'runtime-kind-unknown');
  }, 60_000);

  it('refuses a cron start under the floor at the real checker as the floor refusal', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/5 * * * *'));
    const { checker: _stub, ...realChecker } = world.seams;
    const input = world.input('digest', { seams: realChecker });
    expectRefusal(world, input, 'routine-floor-15-minutes');
    expect(installSchedule(input)).toMatchObject({ detail: expect.stringMatching(/^bots\/digest\/BOT\.md: /) });
  }, 60_000);

  it('refuses a cron start under the floor when another bot in the checkout is under it too', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/5 * * * *'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'notes'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'notes', 'BOT.md'), cronBot('notes', '*/14 * * * *'));
    const { checker: _stub, ...realChecker } = world.seams;
    const input = world.input('digest', { seams: realChecker });
    expectRefusal(world, input, 'routine-floor-15-minutes');
    const result = installSchedule(input);
    expect(result).toMatchObject({ detail: expect.stringMatching(/^bots\/digest\/BOT\.md: /) });
    expect(!result.ok && result.detail).not.toContain('bots/notes/BOT.md');
  }, 60_000);

  it('refuses a posture the runner would refuse at the real checker, naming it', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'native'));
    const { checker: _stub, ...realChecker } = world.seams;
    const input = world.input('digest', { seams: realChecker });
    expectRefusal(world, input, 'executor-kind-native');
    expect(installSchedule(input)).toMatchObject({ detail: expect.stringContaining('executor-kind-native') });
  }, 60_000);

  it('still refuses a posture the runner would refuse when the checker passes it', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'native'));
    expectRefusal(world, world.input('digest'), 'posture-refused');
  });

  it('refuses a cron start under fifteen minutes', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/5 * * * *'));
    expectRefusal(world, world.input(), 'routine-floor-15-minutes');
    expect(installSchedule(world.input())).toMatchObject({ detail: 'bots/digest/BOT.md: "*/5 * * * *" is under the 900-second floor' });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *'));
    expect(installSchedule(world.input())).toMatchObject({ ok: true });
  });

  it('refuses a Skilled tree that is a linked worktree, naming the fix', () => {
    const world = installWorld();
    const worktree = join(tempDir('bots-wt-'), 'wt');
    spawnSync('git', ['-C', world.skilledTree, '-c', 'user.email=t@example.invalid', '-c', 'user.name=t', 'commit', '-q', '--allow-empty', '-m', 'x'], { env: isolatedEnv() });
    spawnSync('git', ['-C', world.skilledTree, 'worktree', 'add', '-q', worktree], { env: isolatedEnv() });
    const result = installSchedule(world.input('digest', { skilledTree: worktree }));
    expect(result).toMatchObject({ ok: false, reason: 'skilled-tree-refused' });
    expect(!result.ok && result.detail).toContain('skilled-tree-is-worktree');
  });

  it('refuses a bot with nothing to schedule', () => {
    const world = installWorld();
    mkdirSync(join(world.checkoutRoot, 'bots', 'by-hand'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'by-hand', 'BOT.md'), ['---', 'id: by-hand', 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Body.', ''].join('\n'));
    expectRefusal(world, world.input('by-hand'), 'trigger-not-cron');
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'by-hand')).toBeNull();
  });

  it('checks the run root without writing into the Skilled tree', () => {
    const tree = tempSkilledTree(true);
    const checked = checkRunFolder({ skilledTree: tree, identity: IDENTITY, runId: 'probe' });
    expect(checked.ok).toBe(true);
    expect(existsSync(runRoot(tree))).toBe(false);
    expect(checkRunFolder({ skilledTree: tempSkilledTree(false), identity: IDENTITY, runId: 'probe' })).toMatchObject({ ok: false, reason: 'run-folder-not-ignored' });
  });
});

// ───────────────────────────────────────────────────────────────────
// LABELS AND CLONES
// ───────────────────────────────────────────────────────────────────

describe('labels', () => {
  it('gives the same bot id in two repositories two labels and two job files', () => {
    const agentsDir = tempDir('bots-agents-');
    const one = installWorld({ identity: 'acme/tool', agentsDir });
    const two = installWorld({ identity: 'other/tool', agentsDir });
    const first = mustInstall(one);
    const second = mustInstall(two);
    expect(first.labels[0]).not.toBe(second.labels[0]);
    expect(readdirSync(agentsDir).sort()).toEqual([`${first.labels[0]}.plist`, `${second.labels[0]}.plist`].sort());
  });

  it('refuses a label another live, registered clone installed, and treats a vanished clone as moved', () => {
    const agentsDir = tempDir('bots-agents-');
    const stateHome = tempDir('bots-state-');
    const first = installWorld({ agentsDir, stateHome });
    mustInstall(first);
    const second = installWorld({ agentsDir, stateHome });
    const before = folderHash(agentsDir);

    const refused = installSchedule(second.input());
    expect(refused).toMatchObject({ ok: false, reason: 'label-held-by-clone' });
    expect(!refused.ok && refused.detail).toContain(first.checkoutRoot);
    expect(folderHash(agentsDir)).toBe(before);

    rmSync(first.checkoutRoot, { recursive: true, force: true });
    const moved = installSchedule(second.input());
    expect(moved.ok).toBe(true);
  });
});

// ───────────────────────────────────────────────────────────────────
// UNINSTALL
// ───────────────────────────────────────────────────────────────────

describe('uninstall', () => {
  it('removes the bot and this identity\'s orphans, keeps the drain job, other repositories and every run folder', () => {
    const agentsDir = tempDir('bots-agents-');
    const world = installWorld({ agentsDir });
    const other = installWorld({ identity: 'other/tool', agentsDir });
    // The other repository's bot has no definition in this checkout, so only the identity check keeps it.
    mkdirSync(join(other.checkoutRoot, 'bots', 'nightly'), { recursive: true });
    writeFileSync(join(other.checkoutRoot, 'bots', 'nightly', 'BOT.md'), cronBot('nightly'));
    mustInstall(world);
    mustInstall(other, 'nightly');
    mustInstall(world, DRAIN_ID);
    // An orphan: a hub job of this identity whose bot definition is gone.
    mkdirSync(join(world.checkoutRoot, 'bots', 'gone'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'gone', 'BOT.md'), cronBot('gone'));
    mustInstall(world, 'gone');
    rmSync(join(world.checkoutRoot, 'bots', 'gone'), { recursive: true });

    const runs = runRoot(world.skilledTree);
    for (const key of ['acme%2Ftool', 'other%2Ftool']) {
      mkdirSync(join(runs, key, 'runs', 'r1'), { recursive: true });
      writeFileSync(join(runs, key, 'runs', 'r1', 'stdout.log'), `evidence of ${key}\n`);
    }
    const runsBefore = folderHash(runs);

    const removed = uninstallSchedule(world.input());
    expect(removed.ok).toBe(true);
    const names = readdirSync(agentsDir).sort();
    const drainLabel = buildDrainLabel(IDENTITY);
    if (!drainLabel.ok) throw new Error(drainLabel.reason);
    expect(names).toEqual([`${drainLabel.value}.plist`, `${labelOf('other/tool', 'nightly')}.plist`].sort());
    expect(removed.ok && removed.value.swept).toEqual([labelOf(IDENTITY, 'gone')]);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')).toBeNull();
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'gone')).toBeNull();
    expect(readInstallRecord(world.stateRoot, IDENTITY, DRAIN_ID)).not.toBeNull();
    expect(folderHash(runs)).toBe(runsBefore);
    expect(removed.ok && removed.value.leftDisabled).toContain(labelOf(IDENTITY, 'digest'));
  });
});

// ───────────────────────────────────────────────────────────────────
// INSTALL RECORD AND NEEDS-REINSTALL CHECK
// ───────────────────────────────────────────────────────────────────

/** A consumer repository whose `.skilled` is a whole link to a separate Skilled checkout. */
function linkedWorld(mode: 'whole' | 'merge'): { world: InstallWorld; skilled: string } {
  const skilled = makeRunnerTree(tempDir('bots-skilled-'));
  const checkoutRoot = tempRepo();
  if (mode === 'whole') {
    symlinkSync(join(skilled, '.skilled'), join(checkoutRoot, '.skilled'));
  } else {
    mkdirSync(join(checkoutRoot, '.skilled'));
    symlinkSync(join(skilled, '.skilled', 'bin'), join(checkoutRoot, '.skilled', 'bin'));
    symlinkSync(join(skilled, '.skilled', 'skills'), join(checkoutRoot, '.skilled', 'skills'));
  }
  return { world: installWorld({ checkoutRoot }), skilled };
}

function vendoredWorld(pin = 'a'.repeat(40)): InstallWorld {
  const checkoutRoot = makeRunnerTree(tempRepo());
  mkdirSync(join(checkoutRoot, 'skilled-overlays'));
  writeFileSync(join(checkoutRoot, 'skilled-overlays', 'overlay-manifest.json'), JSON.stringify({ pin: { commit: pin, checkout: '../upstream' }, overlays: [] }));
  return installWorld({ checkoutRoot });
}

describe('install record', () => {
  it('records the kind, both runner paths, the tree root and a pin only for a vendored tree', () => {
    const plain = installWorld();
    const whole = linkedWorld('whole');
    const merged = linkedWorld('merge');
    const vendored = vendoredWorld();

    const cases: Array<[InstallWorld, string, string]> = [
      [plain, 'checkout', plain.checkoutRoot],
      [whole.world, 'symlink', whole.skilled],
      [merged.world, 'symlink', merged.skilled],
      [vendored, 'vendored', vendored.checkoutRoot],
    ];
    for (const [world, kind, treeRoot] of cases) {
      const report = mustInstall(world);
      const record = readInstallRecord(world.stateRoot, IDENTITY, 'digest');
      expect(record).toMatchObject({
        skilledKind: kind,
        labels: [labelOf(IDENTITY, 'digest')],
        repoRunnerPath: join(world.checkoutRoot, '.skilled', 'bin', 'bots.cjs'),
        repoRunnerRealPath: join(treeRoot, '.skilled', 'bin', 'bots.cjs'),
        plistRunnerPath: join(treeRoot, '.skilled', 'bin', 'bots.cjs'),
        treeRoot,
        pinCommit: kind === 'vendored' ? 'a'.repeat(40) : null,
        hold: 'first-install',
      });
      expect((plistJson(report.plistPaths[0] as string).ProgramArguments as string[])[1]).toBe(join(treeRoot, '.skilled', 'bin', 'bots.cjs'));
      expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).installs)).toEqual(['digest.json']);
    }
  });

  it('reads a merged link as a symlink from the real path, not from .skilled', () => {
    const { world } = linkedWorld('merge');
    const detected = detectSkilledTree(world.checkoutRoot);
    expect(detected.ok && detected.value.kind).toBe('symlink');
  });

  it('pins the operator and the full-access flag', () => {
    // The operator is the OS user that ran the install, and absent when there is none to name.
    const operator = osActor();
    const operatorPin = operator === null ? {} : { [PINNED_OPERATOR_ENV]: operator };
    const granted = installWorld();
    const plain = installWorld();
    const grantedReport = mustInstall(granted, 'digest', { fullAccess: true });
    const plainReport = mustInstall(plain);

    expect(readInstallRecord(granted.stateRoot, IDENTITY, 'digest')).toMatchObject({ operator, fullAccess: true });
    expect(readInstallRecord(plain.stateRoot, IDENTITY, 'digest')).toMatchObject({ operator, fullAccess: false });

    const grantedJob = plistJson(grantedReport.plistPaths[0] as string).EnvironmentVariables as Record<string, string>;
    expect(grantedJob).toMatchObject({ ...operatorPin, [FULL_ACCESS_ENV]: '1' });
    const plainJob = plistJson(plainReport.plistPaths[0] as string).EnvironmentVariables as Record<string, string>;
    expect(plainJob).toMatchObject(operatorPin);
    expect(Object.keys(plainJob)).not.toContain(FULL_ACCESS_ENV);

    // Every verb resolves under the job's own environment, so the operator and the grant reach it too.
    const verbs = jobEnv({ checkoutRoot: granted.checkoutRoot, botId: 'digest', env: granted.env, seams: granted.seams });
    expect(verbs).toMatchObject({ ...operatorPin, [FULL_ACCESS_ENV]: '1' });

    // The drain job names the operator and never carries the grant, which belongs to one bot.
    const drain = installWorld();
    const drainJob = plistJson(mustInstall(drain, DRAIN_ID).plistPaths[0] as string).EnvironmentVariables as Record<string, string>;
    expect(drainJob).toMatchObject(operatorPin);
    expect(Object.keys(drainJob)).not.toContain(FULL_ACCESS_ENV);
  });
});

describe('needs-reinstall check', () => {
  function checkOf(world: InstallWorld) {
    return checkInstalls({ stateRoot: world.stateRoot, identity: IDENTITY, agentsDir: world.agentsDir }).find((row) => row.botId === 'digest');
  }

  it('flags a removed runner, then reads ok after a reinstall', () => {
    const { world, skilled } = linkedWorld('whole');
    mustInstall(world);
    const runner = join(skilled, '.skilled', 'bin', 'bots.cjs');
    renameSync(runner, `${runner}.moved`);
    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: expect.arrayContaining(['runner-missing']) });
    renameSync(`${runner}.moved`, runner);
    mustInstall(world);
    expect(checkOf(world)).toMatchObject({ status: 'ok', reasons: [] });
  });

  it('flags a retargeted link, then reads ok after a reinstall', () => {
    const { world } = linkedWorld('whole');
    mustInstall(world);
    const elsewhere = makeRunnerTree(tempDir('bots-skilled-'));
    rmSync(join(world.checkoutRoot, '.skilled'));
    symlinkSync(join(elsewhere, '.skilled'), join(world.checkoutRoot, '.skilled'));
    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: ['runner-retargeted'] });
    const reinstalled = mustInstall(world);
    expect(reinstalled.check).toMatchObject({ status: 'ok', reasons: [] });
    expect((plistJson(reinstalled.plistPaths[0] as string).ProgramArguments as string[])[1]).toBe(join(elsewhere, '.skilled', 'bin', 'bots.cjs'));
  });

  it('flags a changed kind, then reads ok after a reinstall', () => {
    const { world } = linkedWorld('whole');
    mustInstall(world);
    rmSync(join(world.checkoutRoot, '.skilled'));
    makeRunnerTree(world.checkoutRoot);
    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: expect.arrayContaining(['kind-changed', 'runner-retargeted']) });
    mustInstall(world);
    expect(checkOf(world)).toMatchObject({ status: 'ok', reasons: [] });
  });

  it('flags a re-pinned vendored tree, whose paths never moved, then reads ok after a reinstall', () => {
    const world = vendoredWorld('a'.repeat(40));
    mustInstall(world);
    writeFileSync(join(world.checkoutRoot, 'skilled-overlays', 'overlay-manifest.json'), JSON.stringify({ pin: { commit: 'b'.repeat(40) }, overlays: [] }));
    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: ['pin-changed'] });
    mustInstall(world);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.pinCommit).toBe('b'.repeat(40));
    expect(checkOf(world)).toMatchObject({ status: 'ok', reasons: [] });
  });

  it('reads no record whose labels are not hub labels, so uninstall deletes nothing outside the agents folder', () => {
    const world = installWorld();
    mustInstall(world);
    const recordPath = join(identityStatePaths(world.stateRoot, IDENTITY).installs, 'digest.json');
    const record = JSON.parse(readFileSync(recordPath, 'utf8')) as { labels: string[] };
    const outside = join(world.agentsDir, '..', 'outside.plist');
    writeFileSync(outside, 'not a job\n');
    writeFileSync(recordPath, JSON.stringify({ ...record, labels: ['../outside'] }));

    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')).toBeNull();
    expect(uninstallSchedule(world.input()).ok).toBe(true);
    expect(existsSync(outside)).toBe(true);
    expect(readdirSync(world.agentsDir)).toEqual([]);
  });

  it('flags a hub label with no record, and writes and calls nothing', () => {
    const world = installWorld();
    mustInstall(world);
    rmSync(join(identityStatePaths(world.stateRoot, IDENTITY).installs, 'digest.json'));
    const stateBefore = folderHash(world.stateRoot);
    const agentsBefore = folderHash(world.agentsDir);
    world.scheduler.calls = [];

    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: ['record-missing'] });
    expect(folderHash(world.stateRoot)).toBe(stateBefore);
    expect(folderHash(world.agentsDir)).toBe(agentsBefore);
    expect(world.scheduler.calls).toEqual([]);
  });
});

// ───────────────────────────────────────────────────────────────────
// EXECUTOR PIN
// ───────────────────────────────────────────────────────────────────

describe('executor pin', () => {
  /** A folder outside launchd's PATH holding a stand-in `codex` that starts through env node. */
  function stubExecutor(): string {
    const bin = tempDir('bots-exec-');
    writeFileSync(join(bin, 'codex'), '#!/usr/bin/env node\n');
    chmodSync(join(bin, 'codex'), 0o755);
    return bin;
  }

  function checkOf(world: InstallWorld) {
    return checkInstalls({ stateRoot: world.stateRoot, identity: IDENTITY, agentsDir: world.agentsDir }).find((row) => row.botId === 'digest');
  }

  function buildsUnder(env: NodeJS.ProcessEnv, cwd: string): () => unknown {
    const executor = { kind: 'cli-codex', model: null, sandboxMode: 'read-only' } as unknown as Parameters<typeof lineageCommandBuilder>[0]['executor'];
    return () => lineageCommandBuilder({ executor, prompt: 'Count the open notes.', env, cwd, lineageDir: null });
  }

  it('pins the executor the shell resolves, and a scheduled fire finds it under the bare PATH', () => {
    const bin = stubExecutor();
    const world = installWorld();
    mustInstall(world, 'digest', { env: { ...world.env, PATH: `${bin}:${LAUNCHD_PATH}` } });
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.executor).toEqual({ kind: 'cli-codex', path: join(bin, 'codex') });

    const bare = { ...world.env, PATH: LAUNCHD_PATH };
    expect(buildsUnder(bare, world.checkoutRoot)).toThrow(/unavailable/);
    const runEnv = scheduledRunEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: bare, seams: world.seams });
    expect(String(runEnv.PATH).split(':').slice(0, 2)).toEqual([bin, dirname(process.execPath)]);
    expect(buildsUnder(runEnv, world.checkoutRoot)).not.toThrow();
    const job = plistJson(join(world.agentsDir, `${labelOf(IDENTITY, 'digest')}.plist`));
    expect(Object.keys((job.EnvironmentVariables as Record<string, string> | undefined) ?? {})).not.toContain('PATH');
  });

  it('leaves the PATH alone when the definition now names another kind', () => {
    const bin = stubExecutor();
    const world = installWorld();
    mustInstall(world, 'digest', { env: { ...world.env, PATH: `${bin}:${LAUNCHD_PATH}` } });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-claude-code'));
    const bare = { ...world.env, PATH: LAUNCHD_PATH };
    expect(scheduledRunEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: bare, seams: world.seams }).PATH).toBe(LAUNCHD_PATH);
  });

  it('installs with a null pin when the executor does not resolve, and changes no PATH', () => {
    const world = installWorld();
    const bare = { ...world.env, PATH: LAUNCHD_PATH };
    mustInstall(world, 'digest', { env: bare });
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.executor).toEqual({ kind: 'cli-codex', path: null });
    expect(scheduledRunEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: bare, seams: world.seams }).PATH).toBe(LAUNCHD_PATH);
    expect(checkOf(world)).toMatchObject({ status: 'ok', reasons: [] });
  });

  it('pins every resolvable executor for the drain job, and a drain pass hands its runs that PATH', async () => {
    const bin = stubExecutor();
    const world = installWorld();
    mustInstall(world, DRAIN_ID, { env: { ...world.env, PATH: `${bin}:${LAUNCHD_PATH}` } });
    const record = readInstallRecord(world.stateRoot, IDENTITY, DRAIN_ID);
    expect(record?.executors).toContainEqual({ kind: 'cli-codex', path: join(bin, 'codex') });
    expect(record?.executors?.every((pin) => pin.path !== null)).toBe(true);

    let seen: NodeJS.ProcessEnv | undefined;
    const capture = (input: DrainInput) => {
      seen = input.env;
      return drainQueue(input);
    };
    const bare = { ...world.env, PATH: LAUNCHD_PATH };
    await scheduledDrain({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: bare, drain: capture });
    expect(String(seen?.PATH).split(':').slice(0, 2)).toEqual([bin, dirname(process.execPath)]);
    const drainLabel = buildDrainLabel(IDENTITY);
    if (!drainLabel.ok) throw new Error(drainLabel.reason);
    const job = plistJson(join(world.agentsDir, `${drainLabel.value}.plist`));
    expect(Object.keys((job.EnvironmentVariables as Record<string, string> | undefined) ?? {})).not.toContain('PATH');

    rmSync(join(bin, 'codex'));
    const row = checkInstalls({ stateRoot: world.stateRoot, identity: IDENTITY, agentsDir: world.agentsDir }).find((candidate) => candidate.botId === DRAIN_ID);
    expect(row).toMatchObject({ status: 'needs-reinstall', reasons: ['executor-missing'] });
  });

  it('flags a pinned executor that is gone as executor-missing', () => {
    const bin = stubExecutor();
    const world = installWorld();
    mustInstall(world, 'digest', { env: { ...world.env, PATH: `${bin}:${LAUNCHD_PATH}` } });
    rmSync(join(bin, 'codex'));
    expect(checkOf(world)).toMatchObject({ status: 'needs-reinstall', reasons: ['executor-missing'] });
  });
});

// ───────────────────────────────────────────────────────────────────
// DRAIN JOB
// ───────────────────────────────────────────────────────────────────

describe('drain job', () => {
  it('watches only the inbox under the drain label, throttled, through the same held install', () => {
    const world = installWorld();
    const report = mustInstall(world, DRAIN_ID);
    expect(report.hold).toBe('first-install');
    const job = plistJson(report.plistPaths[0] as string);
    const drainLabel = buildDrainLabel(IDENTITY);
    expect(drainLabel.ok && job.Label).toBe(drainLabel.ok ? drainLabel.value : '');
    const watched = job.QueueDirectories as string[];
    const queue = identityStatePaths(world.stateRoot, IDENTITY).requests;
    expect(watched).toEqual([queue.inbox]);
    expect(watched[0]?.endsWith(join('requests', 'inbox'))).toBe(true);
    for (const sibling of ['tmp', 'claimed', 'done', 'quarantine', 'seen'] as const) {
      expect(queue[sibling].startsWith(`${queue.inbox}/`)).toBe(false);
    }
    expect(job.ThrottleInterval).toBe(DRAIN_THROTTLE_SECONDS);
    expect((job.ProgramArguments as string[]).slice(2, 4)).toEqual(['drain', '--scheduled']);
  });

  it('backs off after a drain that stops on a setup fault, so the unemptied folder does not spin', async () => {
    const world = botWorld();
    // A Skilled tree with no ignore line refuses every run folder: a setup fault that hits every request.
    writeFileSync(join(world.skilledTree, '.gitignore'), '');
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'test', eventId: 'evt-1', prompt: '' }, world.env);
    expect(sent.ok).toBe(true);
    let passes = 0;
    const counted = (input: DrainInput) => {
      passes += 1;
      return drainQueue(input);
    };
    const base = { checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: world.env, runOptions: { guard: { ancestryCmdlines: [], statePaths: [] } }, drain: counted };
    const t0 = new Date('2026-11-23T09:00:00Z');

    const stopped = await scheduledDrain({ ...base, now: t0 });
    expect(stopped).toMatchObject({ kind: 'refused', reason: 'drain-stopped' });
    expect(entries(queueOf(world).inbox)).toHaveLength(1);
    expect(readDrainBackoff(world.stateRoot, IDENTITY)).toMatchObject({ failures: 1, until: new Date(t0.getTime() + DRAIN_BACKOFF_BASE_SECONDS * 1000).toISOString() });

    // Every start inside the window returns at once, without a pass.
    const inboxBefore = folderHash(queueOf(world).inbox);
    const waiting = await scheduledDrain({ ...base, now: new Date(t0.getTime() + DRAIN_THROTTLE_SECONDS * 1000) });
    expect(waiting.kind).toBe('backing-off');
    expect(passes).toBe(1);
    expect(folderHash(queueOf(world).inbox)).toBe(inboxBefore);

    // Past the window, a second fault doubles it.
    const t1 = new Date(t0.getTime() + (DRAIN_BACKOFF_BASE_SECONDS + 1) * 1000);
    const again = await scheduledDrain({ ...base, now: t1 });
    expect(again.kind).toBe('refused');
    expect(passes).toBe(2);
    expect(readDrainBackoff(world.stateRoot, IDENTITY)).toMatchObject({ failures: 2, until: new Date(t1.getTime() + 2 * DRAIN_BACKOFF_BASE_SECONDS * 1000).toISOString() });

    // Fixed setup: the next pass after the window drains and clears the back-off.
    writeFileSync(join(world.skilledTree, '.gitignore'), '.skilled/skills/.state/*/*\n');
    const drained = await scheduledDrain({ ...base, now: new Date(t1.getTime() + (2 * DRAIN_BACKOFF_BASE_SECONDS + 1) * 1000) });
    expect(drained.kind).toBe('drained');
    expect(entries(queueOf(world).inbox)).toEqual([]);
    expect(readDrainBackoff(world.stateRoot, IDENTITY)).toBeNull();
  }, 120_000);
});

describe('PF-08 an empty scheduled drain', () => {
  it('clears the stamp and loads no drain', async () => {
    const world = botWorld();
    const now = new Date('2026-11-23T09:00:00Z');
    writeStateFile(drainBackoffFile(world.stateRoot, IDENTITY), { failures: 1, until: new Date(now.getTime() - 60_000).toISOString(), reason: 'x' });
    let loads = 0;
    vi.doMock('../lib/request-drain.js', () => {
      loads += 1;
      return {
        drainQueue: () => {
          throw new Error('an empty pass must not load the drain');
        },
      };
    });
    try {
      const outcome = await scheduledDrain({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: world.env, now });
      expect(outcome).toEqual({ kind: 'drained', report: { lines: [], claimedAtStart: [], remaining: 0 } });
      expect(loads).toBe(0);
      expect(readDrainBackoff(world.stateRoot, IDENTITY)).toBeNull();
    } finally {
      vi.doUnmock('../lib/request-drain.js');
    }
  }, 60_000);

  it('a held stamp still waits', async () => {
    const world = botWorld();
    const now = new Date('2026-11-23T09:00:00Z');
    writeStateFile(drainBackoffFile(world.stateRoot, IDENTITY), { failures: 1, until: new Date(now.getTime() + 60_000).toISOString(), reason: 'x' });

    const outcome = await scheduledDrain({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: world.env, now });
    expect(outcome.kind).toBe('backing-off');
  }, 60_000);

  it('a queued request still drains', async () => {
    const world = botWorld();
    approveBots(world);
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'test', eventId: 'evt-1', prompt: '' }, world.env);
    expect(sent.ok).toBe(true);

    const outcome = await scheduledDrain({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      env: world.env,
      now: new Date('2026-11-23T09:00:00Z'),
      runOptions: { guard: { ancestryCmdlines: [], statePaths: [] } },
    });
    expect(outcome.kind).toBe('drained');
    if (outcome.kind !== 'drained') throw new Error(outcome.kind);
    expect(outcome.report.lines).toHaveLength(1);
    expect(outcome.report.lines[0]?.outcome).toBe('ran');
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// BARE PATH START
// ───────────────────────────────────────────────────────────────────

describe('a rendered job', () => {
  it('starts the real runner under the bare PATH and records the slot it fired for', () => {
    // The checkout links the real .skilled, so the job names the real CLI and runtime.
    const checkoutRoot = tempRepo();
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(checkoutRoot, '.skilled'));
    const world = installWorld({ checkoutRoot });
    const stateRoot = tempDir('bots-pinned-state-');
    writeConfig(checkoutRoot, { identity: IDENTITY, stateRoot });
    writeFileSync(join(checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] bare path probe'\""]));
    const report = mustInstall(world);
    const job = plistJson(report.plistPaths[0] as string);
    // A config state root needs no state home. The job still pins that root, the identity and the operator, plus its fire marker.
    const operator = osActor();
    expect(job.EnvironmentVariables).toEqual({
      [PINNED_STATE_ROOT_ENV]: stateRoot,
      [PINNED_IDENTITY_ENV]: IDENTITY,
      ...(operator === null ? {} : { [PINNED_OPERATOR_ENV]: operator }),
      [SCHEDULED_FIRE_ENV]: '1',
    });

    const run = fireJob(report.plistPaths[0] as string, tempDir('bots-home-'));
    expect(run.stderr).toContain('refused before dispatch (precheck-silent)');
    expect(run.status).toBe(4);

    const folder = identityStatePaths(stateRoot, IDENTITY).records;
    const [name] = readdirSync(folder);
    const record = JSON.parse(readFileSync(join(folder, name as string), 'utf8')) as { request: { firedSlot: string | null }; dispatch: Record<string, unknown> };
    expect(record.dispatch.source).toBe('schedule');
    expect(typeof record.dispatch.scheduledAt).toBe('string');
    expect(record.request.firedSlot).toBe(record.dispatch.scheduledAt);
    // Started by hand, not at a slot: the class depends on where in the 15-minute period the test runs.
    expect(['on-time', 'late']).toContain(record.dispatch.latenessClass);
    expect(record.dispatch.latenessSeconds as number).toBeLessThan(900);
  }, 60_000);
});

describe('a job installed from a shell state home', () => {
  it('fires its run and its drain against the state root the install recorded', () => {
    // No state root in the config: the installing shell's XDG_STATE_HOME decides it.
    const world = botWorld();
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] state home probe'\""]));
    const seams: Partial<InstallerSeams> = {
      agentsDir: tempDir('bots-agents-'),
      accountHome: tempDir('bots-account-'),
      domain: DOMAIN,
      launchctl: new FakeScheduler().launchctl,
      plutil: realPlutil([]),
      checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
    };
    const install = (botId: string) => {
      const result = installSchedule({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, botId, env: world.env, seams });
      if (!result.ok) throw new Error(`${result.reason}: ${result.detail ?? ''}`);
      return result.value;
    };
    const bot = install('digest');
    const drain = install(DRAIN_ID);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')).not.toBeNull();
    expect(readInstallRecord(world.stateRoot, IDENTITY, DRAIN_ID)).not.toBeNull();

    // launchd gives a job its bare environment plus the job file's own values, never the installing shell's.
    const bareHome = tempDir('bots-home-');
    const start = (plistPath: string) => fireJob(plistPath, bareHome);

    const fired = start(bot.plistPaths[0] as string);
    expect(fired.stderr).toContain('refused before dispatch (precheck-silent)');
    expect(fired.status).toBe(4);
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).records)).toHaveLength(1);

    // The drain finds the request the shell queued, so it reads the same inbox; a setup fault keeps it there.
    writeFileSync(join(world.skilledTree, '.gitignore'), '');
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'test', eventId: 'evt-home', prompt: '' }, world.env);
    expect(sent.ok).toBe(true);
    const drained = start(drain.plistPaths[0] as string);
    expect(drained.stderr).toContain('backs off until');
    expect(readDrainBackoff(world.stateRoot, IDENTITY)?.failures).toBe(1);

    // Nothing landed under the default state root the bare environment would otherwise resolve.
    expect(existsSync(join(bareHome, '.local', 'state'))).toBe(false);
  }, 120_000);
});

describe('operator verbs from a shell with another state home', () => {
  function installedFromStateHome() {
    const world = botWorld();
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] stop probe'\""]));
    const scheduler = new FakeScheduler();
    const seams: Partial<InstallerSeams> = {
      agentsDir: tempDir('bots-agents-'),
      accountHome: tempDir('bots-account-'),
      domain: DOMAIN,
      launchctl: scheduler.launchctl,
      plutil: realPlutil([]),
      checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
    };
    const base = { checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, botId: 'digest', seams };
    const installed = installSchedule({ ...base, env: world.env });
    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);
    expect(enableSchedule({ ...base, env: world.env }).ok).toBe(true);
    return { world, scheduler, seams, base, plistPath: installed.value.plistPaths[0] as string, label: labelOf(IDENTITY, 'digest') };
  }

  it('stops the job at the scheduler and writes the run-layer switch where the job reads it', () => {
    const { world, scheduler, base, plistPath, label } = installedFromStateHome();
    const other = { ...world.env, XDG_STATE_HOME: tempDir('bots-other-state-') };
    const unset = { ...world.env };
    delete unset.XDG_STATE_HOME;
    for (const shell of [other, unset]) expect(jobEnv({ ...base, env: shell }).XDG_STATE_HOME).toBe(world.stateHome);

    // What bots disable does: the run-layer switch first, then the scheduler.
    const context = resolveBotContext({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: jobEnv({ ...base, env: other }) });
    if (!context.ok) throw new Error(context.reason);
    expect(context.value.stateRoot).toBe(world.stateRoot);
    expect(setSwitch(context.value.stateRoot, IDENTITY, 'digest', 'disabled').ok).toBe(true);
    const disabled = disableSchedule({ ...base, env: other });
    expect(disabled).toMatchObject({ ok: true, value: { installed: true, labels: [label] } });
    expect(scheduler.disabled.get(label)).toBe(true);
    expect(scheduler.loaded.has(label)).toBe(false);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.hold).toBe('operator');
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'disabled')).not.toBeNull();
    expect(existsSync(join(other.XDG_STATE_HOME as string, 'system-skilled-bots'))).toBe(false);

    // A fire under the job's own environment finds the switch and refuses.
    const fired = fireJob(plistPath, tempDir('bots-home-'));
    expect(fired.stderr).toContain('refused before dispatch (disabled)');
    expect(fired.status).toBe(4);
  }, 120_000);

  it('still disables the label when no install record is found', () => {
    const { world, scheduler, base, label } = installedFromStateHome();
    rmSync(join(identityStatePaths(world.stateRoot, IDENTITY).installs, 'digest.json'));
    const disabled = disableSchedule({ ...base, env: world.env });
    expect(disabled).toMatchObject({ ok: true, value: { installed: true, labels: [label] } });
    expect(scheduler.disabled.get(label)).toBe(true);
    expect(scheduler.loaded.has(label)).toBe(false);
  }, 60_000);
});

describe('an operator verb before any install from a shell that pins the state root', () => {
  it('resolves the pin, the root the install from the same shell resolves', () => {
    const world = installWorld();
    const pin = tempDir('bots-pinned-root-');
    // No job file is installed yet, so the fallback answers rather than a job's own values.
    const shell: NodeJS.ProcessEnv = { ...world.env, [PINNED_STATE_ROOT_ENV]: pin };
    const verbs = jobEnv({ checkoutRoot: world.checkoutRoot, botId: DRAIN_ID, env: shell, seams: world.seams });
    expect(userStateRoot(defaultRepoConfig(), verbs)).toBe(resolve(pin));
    // The install resolves its root from that shell and carries the pin into the job it writes, so the two agree.
    expect(userStateRoot(defaultRepoConfig(), verbs)).toBe(userStateRoot(defaultRepoConfig(), shell));

    mustInstall(world, 'digest', { env: { ...shell, [PINNED_IDENTITY_ENV]: IDENTITY } });
    expect(readInstallRecord(resolve(pin), IDENTITY, 'digest')).not.toBeNull();
    expect(userStateRoot(defaultRepoConfig(), jobEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: shell, seams: world.seams }))).toBe(resolve(pin));
  });
});

describe('a reinstall from a shell with another state home', () => {
  it('refuses state-home-changed and writes nothing, and the same state home still meets the kill switch', () => {
    const stateHome = tempDir('bots-state-a-');
    const world = installWorld({ stateHome });
    mustInstall(world);
    expect(enableSchedule(world.input()).ok).toBe(true);
    expect(disableSchedule(world.input()).ok).toBe(true);
    const agentsBefore = folderHash(world.agentsDir);
    const stateBefore = folderHash(stateHome);

    const other = { ...world.env, XDG_STATE_HOME: tempDir('bots-state-b-') };
    const unset = { ...world.env };
    delete unset.XDG_STATE_HOME;
    for (const env of [other, unset]) {
      world.scheduler.calls = [];
      const refused = installSchedule(world.input('digest', { env }));
      expect(refused).toMatchObject({ ok: false, reason: STATE_HOME_CHANGED });
      expect(!refused.ok && refused.detail).toContain(`XDG_STATE_HOME=${stateHome}`);
      expect(!refused.ok && refused.detail).toContain(userStateRoot(defaultRepoConfig(), world.env));
      expect(world.scheduler.calls).toEqual([]);
    }
    expect(readdirSync(other.XDG_STATE_HOME as string)).toEqual([]);
    expect(existsSync(join(unset.HOME as string, '.local', 'state'))).toBe(false);
    expect(folderHash(world.agentsDir)).toBe(agentsBefore);
    expect(folderHash(stateHome)).toBe(stateBefore);

    expect(installSchedule(world.input())).toMatchObject({ ok: false, reason: 'label-kill-switch' });
  });
});

describe('the CLI from a shell with another state home', () => {
  // The CLI runs for real; launchctl is answered by an intercept loaded with --require and never reaches the scheduler.
  function cliWorld() {
    const world = botWorld();
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] cli probe'\""]));
    // The job file sits where the CLI's own default seams look: the temp HOME's agents folder.
    const installed = installSchedule({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      botId: 'digest',
      env: world.env,
      seams: { agentsDir: join(world.home, 'Library', 'LaunchAgents'), accountHome: world.home, domain: DOMAIN, launchctl: new FakeScheduler().launchctl, plutil: realPlutil([]), checker: () => ({ exitCode: 0, lines: [] }) },
    });
    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);
    const log = join(tempDir('bots-launchctl-log-'), 'calls.jsonl');
    const otherHome = tempDir('bots-state-other-');
    const cli = (args: string[]) => spawnSync(process.execPath, ['--require', INTERCEPT, BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot,
      env: { ...world.env, XDG_STATE_HOME: otherHome, BOTS_TEST_LAUNCHCTL_LOG: log, BOTS_TEST_ACCOUNT_HOME: world.home },
      encoding: 'utf8',
      timeout: 60_000,
    });
    const calls = () => (existsSync(log) ? readFileSync(log, 'utf8').trim().split('\n').map((line) => JSON.parse(line) as string[]) : []);
    return { world, cli, calls, otherHome, label: labelOf(IDENTITY, 'digest') };
  }

  it('bots disable writes the switch under the job\'s state root and disables the label', () => {
    const { world, cli, calls, otherHome, label } = cliWorld();
    const run = cli(['disable', 'digest']);
    expect(run.status).toBe(0);
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'disabled')).not.toBeNull();
    expect(existsSync(join(otherHome, 'system-skilled-bots'))).toBe(false);
    expect(calls()).toContainEqual(['disable', expect.stringMatching(new RegExp(`/${label.replace(/\./g, '\\.')}$`))]);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')?.hold).toBe('operator');
  }, 60_000);

  it('bots pause writes the switch under the job\'s state root', () => {
    const { world, cli, calls, otherHome } = cliWorld();
    const run = cli(['pause', 'digest']);
    expect(run.status).toBe(0);
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'paused')).not.toBeNull();
    expect(existsSync(join(otherHome, 'system-skilled-bots'))).toBe(false);
    expect(calls()).toEqual([]);
  }, 60_000);

  it('bots disable stops the schedule of a bot whose BOT.md is gone, and sets no switch', () => {
    const { world, cli, calls, label } = cliWorld();
    rmSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    const run = cli(['disable', 'digest']);
    expect(run.status).toBe(0);
    expect(run.stdout).toContain('schedule disabled; no run-layer switch was set');
    expect(calls()).toContainEqual(['disable', expect.stringMatching(new RegExp(`/${label.replace(/\./g, '\\.')}$`))]);
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'disabled')).toBeNull();
  }, 60_000);
});

describe('job paths', () => {
  it('accepts a ~ inside a name, as in iCloud Drive, and refuses a shell variable', () => {
    const icloud = '/Users/someone/Library/Mobile Documents/com~apple~CloudDocs/repo';
    const input = { label: 'com.skilled.bots.a_2fb.digest.0', interpreter: process.execPath, runnerPath: BOTS_CLI, botId: 'digest', scheduleIndex: 0, skilledTree: icloud, translation: { kind: 'interval', startInterval: 300 } as const, logPath: '/tmp/x.log' };
    expect(renderBotPlist({ ...input, checkoutRoot: icloud }).ok).toBe(true);
    expect(renderBotPlist({ ...input, checkoutRoot: '/Users/$USER/repo' })).toMatchObject({ ok: false, reason: 'path-not-absolute', detail: 'checkoutRoot' });
  });
});

describe('the default agents folder', () => {
  it('sits under the account home, whatever HOME says', () => {
    const saved = process.env.HOME;
    process.env.HOME = tempDir('bots-shell-home-');
    try {
      const seams = defaultSeams();
      expect(seams.accountHome).toBe(accountHome());
      expect(seams.agentsDir).toBe(join(accountHome(), 'Library', 'LaunchAgents'));
      expect(seams.agentsDir.startsWith(process.env.HOME)).toBe(false);
    } finally {
      process.env.HOME = saved;
    }
  });
});

// ───────────────────────────────────────────────────────────────────
// CLI
// ───────────────────────────────────────────────────────────────────

describe('schedule verbs', () => {
  it('exits 2 with usage when schedule install has no id', () => {
    const run = spawnSync(process.execPath, [BOTS_CLI, 'schedule', 'install'], { encoding: 'utf8', env: isolatedEnv(), cwd: tempDir() });
    expect(run.status).toBe(2);
    expect(run.stderr).toContain('schedule install needs a bot id');
    expect(run.stderr).toContain('usage: bots');
  });
});

// ───────────────────────────────────────────────────────────────────
// RECHECK AND DRAIN JOB, AS INSTALLED
// ───────────────────────────────────────────────────────────────────

describe('enable rechecks the job as installed', () => {
  it('uses the recorded Skilled tree, not the one the enabling shell names', () => {
    const world = installWorld();
    mustInstall(world);
    const shellTree = join(tempDir('bots-wt-'), 'not-a-tree');
    const enabled = enableSchedule(world.input('digest', { skilledTree: shellTree }));
    expect(enabled.ok).toBe(true);
    expect(world.scheduler.loaded.has(labelOf(IDENTITY, 'digest'))).toBe(true);
  });
});

describe('the drain job as launchd starts it', () => {
  it('backs off through the CLI under the bare PATH, and a start inside the window touches nothing', () => {
    const world = botWorld();
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    // Pin the state root in the config, so the bare environment and the test agree on it.
    writeConfig(world.checkoutRoot, { identity: IDENTITY, stateRoot: world.stateRoot });
    const scheduler = new FakeScheduler();
    const installed = installSchedule({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      botId: DRAIN_ID,
      env: world.env,
      seams: { agentsDir: tempDir('bots-agents-'), accountHome: tempDir('bots-account-'), domain: DOMAIN, launchctl: scheduler.launchctl, plutil: realPlutil([]) },
    });
    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);

    // The fault arrives after install: the Skilled tree stops ignoring run folders.
    writeFileSync(join(world.skilledTree, '.gitignore'), '');
    const sent = enqueueFromCheckout(world.checkoutRoot, { workflowId: 'manual-ok', source: 'test', eventId: 'evt-cli', prompt: '' }, world.env);
    expect(sent.ok).toBe(true);
    const home = tempDir('bots-home-');
    const start = () => fireJob(installed.value.plistPaths[0] as string, home);

    const first = start();
    expect(first.stderr).toContain('backs off until');
    expect(first.status).toBe(1);
    expect(readDrainBackoff(world.stateRoot, IDENTITY)?.failures).toBe(1);

    const inboxBefore = folderHash(queueOf(world).inbox);
    const second = start();
    expect(second.stderr).toContain('backing off until');
    expect(second.status).toBe(0);
    expect(folderHash(queueOf(world).inbox)).toBe(inboxBefore);
    expect(entries(queueOf(world).inbox)).toHaveLength(1);
    expect(readDrainBackoff(world.stateRoot, IDENTITY)?.failures).toBe(1);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// SHELL AND JOB RESOLVE THE SAME IDENTITY AND STATE ROOT
// ───────────────────────────────────────────────────────────────────

describe('an install whose job would resolve another identity', () => {
  it('refuses job-env-diverges when the shell names a CI repository and origin names another, and writes nothing', () => {
    const world = installWorld({ identity: null, checkoutRoot: tempRepo('https://github.com/other/thing.git') });
    const shell = { ...world.env, GITHUB_REPOSITORY: IDENTITY };
    const agentsBefore = folderHash(world.agentsDir);

    const refused = installSchedule(world.input('digest', { env: shell }));
    expect(refused).toMatchObject({ ok: false, reason: JOB_ENV_DIVERGES });
    expect(!refused.ok && refused.detail).toContain(`(${IDENTITY}, ${world.stateRoot})`);
    expect(!refused.ok && refused.detail).toContain(`(other/thing, ${world.stateRoot})`);
    expect(!refused.ok && refused.detail).toContain('bots/config.json');
    expect(folderHash(world.agentsDir)).toBe(agentsBefore);
    expect(readdirSync(world.agentsDir)).toEqual([]);
    expect(world.scheduler.calls).toEqual([]);
    expect(existsSync(world.stateRoot)).toBe(false);

    // The same checkout from a shell that names no repository resolves origin on both sides.
    expect(installSchedule(world.input()).ok).toBe(true);
  });
});

describe('the CLI from a shell that names a CI repository', () => {
  /** A real CLI world whose checkout has an origin remote, installed from `installShell`. */
  function ciWorld(config: Record<string, unknown>, origin: string, installShell: (env: NodeJS.ProcessEnv) => NodeJS.ProcessEnv) {
    const world = botWorld();
    writeConfig(world.checkoutRoot, config);
    spawnSync('git', ['-C', world.checkoutRoot, 'remote', 'add', 'origin', origin], { env: isolatedEnv() });
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] ci probe'\""]));
    const home = tempDir('bots-account-');
    const installed = installSchedule({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      botId: 'digest',
      env: installShell(world.env),
      seams: { agentsDir: join(home, 'Library', 'LaunchAgents'), accountHome: home, domain: DOMAIN, launchctl: new FakeScheduler().launchctl, plutil: realPlutil([]), checker: () => ({ exitCode: 0, lines: [] }) },
    });
    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);
    const cli = (args: string[]) => spawnSync(process.execPath, ['--require', INTERCEPT, BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot,
      env: { ...world.env, GITHUB_REPOSITORY: 'ci/elsewhere', BOTS_TEST_LAUNCHCTL_LOG: join(tempDir('bots-launchctl-log-'), 'calls.jsonl'), BOTS_TEST_ACCOUNT_HOME: home },
      encoding: 'utf8',
      timeout: 60_000,
    });
    return { world, home, cli, plistPath: installed.value.plistPaths[0] as string };
  }

  it('installs with a declared identity, and a pause from that shell lands where the job refuses', () => {
    const { world, home, cli, plistPath } = ciWorld({ identity: IDENTITY }, 'https://github.com/other/thing.git', (env) => ({ ...env, GITHUB_REPOSITORY: 'ci/elsewhere' }));
    const paused = cli(['pause', 'digest']);
    expect(paused.status).toBe(0);
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'paused')).not.toBeNull();

    const fired = fireJob(plistPath, home);
    expect(fired.stderr).toContain('refused before dispatch (paused)');
    expect(fired.status).toBe(4);
  }, 120_000);

  it('resolves the origin identity the job uses, not the shell\'s CI repository', () => {
    const { world, home, cli, plistPath } = ciWorld({}, `https://github.com/${IDENTITY}.git`, (env) => env);
    const paused = cli(['pause', 'digest']);
    expect(paused.status).toBe(0);
    expect(readSwitch(world.stateRoot, IDENTITY, 'digest', 'paused')).not.toBeNull();
    expect(existsSync(identityStatePaths(world.stateRoot, 'ci/elsewhere').switches)).toBe(false);

    const fired = fireJob(plistPath, home);
    expect(fired.stderr).toContain('refused before dispatch (paused)');
    expect(fired.status).toBe(4);
  }, 120_000);
});

describe('an install from a shell with another HOME and no state home', () => {
  it('pins the state home the shell resolved, so the job and every verb agree with the install', () => {
    const world = installWorld();
    const shell: NodeJS.ProcessEnv = { ...world.env, HOME: tempDir('bots-other-home-') };
    delete shell.XDG_STATE_HOME;
    const shellRoot = userStateRoot(defaultRepoConfig(), shell);
    expect(shellRoot.startsWith(shell.HOME as string)).toBe(true);

    const report = mustInstall(world, 'digest', { env: shell });
    const job = plistJson(report.plistPaths[0] as string);
    // The operator is the OS user that ran the install, and absent when there is none to name.
    const operator = osActor();
    const pins = { [PINNED_STATE_ROOT_ENV]: shellRoot, [PINNED_IDENTITY_ENV]: IDENTITY, ...(operator === null ? {} : { [PINNED_OPERATOR_ENV]: operator }) };
    expect(job.EnvironmentVariables).toEqual({ XDG_STATE_HOME: join(shell.HOME as string, '.local', 'state'), ...pins, [SCHEDULED_FIRE_ENV]: '1' });
    expect(readInstallRecord(shellRoot, IDENTITY, 'digest')).not.toBeNull();

    // The verbs' environment is the job's minus its fire marker: the bare PATH, the account home, the state home and the pins.
    const verbs = jobEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: world.env, seams: world.seams });
    expect(verbs).toEqual({ PATH: LAUNCHD_PATH, HOME: world.seams.accountHome, XDG_STATE_HOME: join(shell.HOME as string, '.local', 'state'), ...pins });
    expect(userStateRoot(defaultRepoConfig(), verbs)).toBe(shellRoot);
  });
});

// ───────────────────────────────────────────────────────────────────
// JOBS FOUND BY THEIR CHECKOUT, NOT BY THE LABEL BUILT NOW
// ───────────────────────────────────────────────────────────────────

describe('a job installed before the checkout\'s identity changed', () => {
  const OLD = 'acme/tool';

  /** A real CLI world installed under origin `acme/tool`, then given another identity by `change`. */
  function renamedWorld(change: 'origin' | 'config') {
    const world = botWorld();
    writeConfig(world.checkoutRoot, {});
    spawnSync('git', ['-C', world.checkoutRoot, 'remote', 'add', 'origin', `https://github.com/${OLD}.git`], { env: isolatedEnv() });
    symlinkSync(resolve(BOTS_CLI, '..', '..'), join(world.checkoutRoot, '.skilled'));
    mkdirSync(join(world.checkoutRoot, 'bots', 'digest'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), cronBot('digest', '*/15 * * * *', 'cli-codex', ["precheck: \"echo '[SILENT] rename probe'\""]));
    const home = tempDir('bots-account-');
    const agentsDir = join(home, 'Library', 'LaunchAgents');
    const seams: Partial<InstallerSeams> = { agentsDir, accountHome: home, domain: DOMAIN, launchctl: new FakeScheduler().launchctl, plutil: realPlutil([]), checker: () => ({ exitCode: 0, lines: [] }) };
    const base = { checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, botId: 'digest', env: world.env, seams };
    const installed = installSchedule(base);
    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);
    const renamed = change === 'origin' ? 'acme/renamed' : 'acme/declared';
    if (change === 'origin') spawnSync('git', ['-C', world.checkoutRoot, 'remote', 'set-url', 'origin', `https://github.com/${renamed}.git`], { env: isolatedEnv() });
    else writeConfig(world.checkoutRoot, { identity: renamed });
    const log = join(tempDir('bots-launchctl-log-'), 'calls.jsonl');
    const otherHome = tempDir('bots-state-other-');
    const cli = (args: string[]) => spawnSync(process.execPath, ['--require', INTERCEPT, BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot,
      env: { ...world.env, XDG_STATE_HOME: otherHome, BOTS_TEST_LAUNCHCTL_LOG: log, BOTS_TEST_ACCOUNT_HOME: home },
      encoding: 'utf8',
      timeout: 60_000,
    });
    const calls = () => (existsSync(log) ? readFileSync(log, 'utf8').trim().split('\n').map((line) => JSON.parse(line) as string[]) : []);
    return { world, home, agentsDir, seams, base, cli, calls, otherHome, renamed, oldLabel: labelOf(OLD, 'digest'), plistPath: installed.value.plistPaths[0] as string };
  }

  for (const change of ['origin', 'config'] as const) {
    it(`after the ${change} changes it: disable stops the old label and sets the switch where the job reads, and a reinstall refuses identity-changed`, () => {
      const { world, home, agentsDir, seams, base, cli, calls, otherHome, renamed, oldLabel, plistPath } = renamedWorld(change);

      // jobEnv finds the old job by its checkout, so every verb resolves the job's pinned state home.
      expect(jobEnv({ ...base, env: { ...world.env, XDG_STATE_HOME: otherHome } }).XDG_STATE_HOME).toBe(world.stateHome);

      const disabled = cli(['disable', 'digest']);
      expect(disabled.status).toBe(0);
      expect(calls()).toContainEqual(['disable', expect.stringMatching(new RegExp(`/${oldLabel.replace(/\./g, '\\.')}$`))]);
      // The job pinned the identity it was installed under, so the verbs keep to it and the new one gets no switch.
      expect(readSwitch(world.stateRoot, OLD, 'digest', 'disabled')).not.toBeNull();
      expect(readSwitch(world.stateRoot, renamed, 'digest', 'disabled')).toBeNull();
      expect(existsSync(join(otherHome, 'system-skilled-bots'))).toBe(false);

      // The old job, fired under its own environment, resolves its pinned identity and is stopped. A config
      // edit is itself a change nobody approved since the install, so that fire stops on drift first.
      const fired = fireJob(plistPath, home);
      expect(fired.stderr).toContain(change === 'config' ? 'refused before dispatch (definition-drifted): bots/config.json' : 'refused before dispatch (disabled)');
      expect(fired.status).toBe(4);

      // A reinstall would leave two jobs for one bot: it refuses and writes nothing.
      const agentsBefore = folderHash(agentsDir);
      const refused = installSchedule(base);
      expect(refused).toMatchObject({ ok: false, reason: IDENTITY_CHANGED });
      expect(!refused.ok && refused.detail).toContain(oldLabel);
      expect(!refused.ok && refused.detail).toContain('bots schedule uninstall for digest');
      expect(folderHash(agentsDir)).toBe(agentsBefore);

      // The check names it, and uninstall removes the old job and its record.
      const checked = checkInstallsFor(base);
      expect(checked.ok && checked.value).toContainEqual({ botId: 'digest', labels: [oldLabel], status: 'needs-reinstall', reasons: ['identity-changed'] });
      expect(readInstallRecord(world.stateRoot, OLD, 'digest')).not.toBeNull();
      const removed = uninstallSchedule(base);
      expect(removed.ok && removed.value.removed).toContain(oldLabel);
      expect(readdirSync(agentsDir)).toEqual([]);
      expect(readInstallRecord(world.stateRoot, OLD, 'digest')).toBeNull();

      const again = installSchedule(base);
      expect(again.ok && again.value.labels).toEqual([labelOf(renamed, 'digest')]);
      expect(seams.agentsDir).toBe(agentsDir);
    }, 120_000);
  }

  it('disable with no install record still stops the job found by its checkout', () => {
    const { world, base, oldLabel, agentsDir } = renamedWorld('origin');
    const scheduler = new FakeScheduler();
    const label = oldLabel;
    scheduler.loaded.add(label);
    const stopped = disableSchedule({ ...base, seams: { ...base.seams, launchctl: scheduler.launchctl } });
    expect(stopped).toMatchObject({ ok: true, value: { installed: true, labels: [label] } });
    expect(scheduler.disabled.get(label)).toBe(true);
    expect(scheduler.loaded.has(label)).toBe(false);
    expect(readdirSync(agentsDir)).toEqual([`${label}.plist`]);
    expect(readInstallRecord(world.stateRoot, 'acme/renamed', 'digest')).toBeNull();
  }, 60_000);
});

describe('a job installed for another state root', () => {
  it('refuses a reinstall after the config adds a stateRoot, because the drain job watches the old inbox, and the check says so', () => {
    const world = installWorld();
    const report = mustInstall(world, DRAIN_ID);
    const oldInbox = identityStatePaths(world.stateRoot, IDENTITY).requests.inbox;
    expect(plistJson(report.plistPaths[0] as string).QueueDirectories).toEqual([oldInbox]);

    const pinned = tempDir('bots-pinned-state-');
    writeConfig(world.checkoutRoot, { identity: IDENTITY, stateRoot: pinned });
    const agentsBefore = folderHash(world.agentsDir);
    world.scheduler.calls = [];
    const refused = installSchedule(world.input(DRAIN_ID));
    expect(refused).toMatchObject({ ok: false, reason: STATE_HOME_CHANGED });
    expect(!refused.ok && refused.detail).toContain(report.labels[0]);
    expect(!refused.ok && refused.detail).toContain('bots schedule uninstall drain');
    expect(folderHash(world.agentsDir)).toBe(agentsBefore);
    expect(world.scheduler.calls).toEqual([]);
    expect(existsSync(pinned) && readdirSync(pinned)).toEqual([]);

    const checked = checkInstallsFor({ checkoutRoot: world.checkoutRoot, env: world.env, seams: world.seams });
    expect(checked.ok && checked.value).toContainEqual({ botId: DRAIN_ID, labels: report.labels, status: 'needs-reinstall', reasons: ['record-missing', 'state-root-changed'] });

    // Uninstall then install moves the drain job to the inbox resolved now.
    expect(uninstallSchedule(world.input(DRAIN_ID)).ok).toBe(true);
    const moved = mustInstall(world, DRAIN_ID);
    expect(plistJson(moved.plistPaths[0] as string).QueueDirectories).toEqual([identityStatePaths(pinned, IDENTITY).requests.inbox]);
  });
});

describe('a switch set before the first install', () => {
  it('refuses an install whose shell resolves another root than the one a pause was written under', () => {
    const world = installWorld();
    // What bots pause does from a shell with no state home, before any job is installed.
    const unset: NodeJS.ProcessEnv = { ...world.env };
    delete unset.XDG_STATE_HOME;
    const context = resolveBotContext({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: jobEnv({ checkoutRoot: world.checkoutRoot, botId: 'digest', env: unset, seams: world.seams }) });
    if (!context.ok) throw new Error(context.reason);
    expect(context.value.stateRoot).toBe(userStateRoot(defaultRepoConfig(), unset));
    expect(setSwitch(context.value.stateRoot, IDENTITY, 'digest', 'paused').ok).toBe(true);

    const agentsBefore = folderHash(world.agentsDir);
    const refused = installSchedule(world.input());
    expect(refused).toMatchObject({ ok: false, reason: STATE_HOME_CHANGED });
    expect(!refused.ok && refused.detail).toContain(context.value.stateRoot);
    expect(!refused.ok && refused.detail).toContain('digest.paused.json');
    expect(folderHash(world.agentsDir)).toBe(agentsBefore);
    expect(world.scheduler.calls).toEqual([]);
    expect(existsSync(world.stateRoot)).toBe(false);

    // From the shell that wrote the pause, the install goes through and the job reads that switch.
    const installed = installSchedule(world.input('digest', { env: unset }));
    expect(installed.ok).toBe(true);
    expect(readSwitch(context.value.stateRoot, IDENTITY, 'digest', 'paused')).not.toBeNull();
  });
});

describe('the launchctl intercept', () => {
  it('refuses to load without an account home, so no CLI a test starts reads the real one', () => {
    const run = spawnSync(process.execPath, ['--require', INTERCEPT, '-e', ''], {
      env: { PATH: LAUNCHD_PATH, BOTS_TEST_LAUNCHCTL_LOG: join(tempDir('bots-launchctl-log-'), 'calls.jsonl') },
      encoding: 'utf8',
    });
    expect(run.status).not.toBe(0);
    expect(run.stderr).toContain('launchctl-intercept needs BOTS_TEST_ACCOUNT_HOME');
  });
});

describe('install preflight', () => {
  it('refuses a damaged registered-roots file before any job file is written or the scheduler is told', () => {
    const world = installWorld();
    mkdirSync(world.stateRoot, { recursive: true });
    writeFileSync(join(world.stateRoot, 'registered-roots'), '{ not json');

    const result = installSchedule(world.input());
    expect(result).toMatchObject({ ok: false, reason: 'registered-roots-unreadable' });
    expect(readdirSync(world.agentsDir)).toEqual([]);
    expect(world.scheduler.verbs().filter((verb) => !['print', 'print-disabled'].includes(verb))).toEqual([]);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'digest')).toBeNull();
  });
});

describe('a job pins its state root and identity', () => {
  it('resolves every fire and verb under the installed values, whatever a run later writes into bots/config.json', () => {
    const world = installWorld();
    const report = mustInstall(world);
    const job = plistJson(report.plistPaths[0] as string);
    expect(job.EnvironmentVariables).toMatchObject({ SKILLED_BOTS_STATE_ROOT: world.stateRoot, SKILLED_BOTS_IDENTITY: IDENTITY });

    // A run with checkout write access points the config at an empty root and another identity.
    const decoy = tempDir('bots-decoy-root-');
    writeConfig(world.checkoutRoot, { identity: 'decoy/elsewhere', stateRoot: decoy });
    for (const botId of ['digest', DRAIN_ID]) {
      const context = resolveBotContext({ checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, env: jobEnv({ checkoutRoot: world.checkoutRoot, botId, env: world.env, seams: world.seams }) });
      expect(context, botId).toMatchObject({ ok: true, value: { identity: IDENTITY, stateRoot: world.stateRoot } });
    }
  });

  it('approves the installed definition and config, and re-approves the current ones on enable', async () => {
    const { configDigest, digestOf, readApproval } = await import('../lib/approval.js');
    const world = installWorld();
    const botPath = join(world.checkoutRoot, 'bots', 'digest', 'BOT.md');
    mustInstall(world);
    expect(readApproval(world.stateRoot, IDENTITY, 'digest')).toMatchObject({
      approvedBy: 'install',
      definitionDigest: digestOf(readFileSync(botPath)),
      configDigest: configDigest(world.checkoutRoot),
    });

    writeFileSync(botPath, cronBot('digest', '*/30 * * * *'));
    expect(readApproval(world.stateRoot, IDENTITY, 'digest')?.definitionDigest).not.toBe(digestOf(readFileSync(botPath)));
    const enabled = enableSchedule(world.input());
    expect(enabled.ok).toBe(true);
    expect(readApproval(world.stateRoot, IDENTITY, 'digest')).toMatchObject({ approvedBy: 'enable', definitionDigest: digestOf(readFileSync(botPath)) });
  });
});

// ───────────────────────────────────────────────────────────────────
// NAMED CHECKER REFUSAL AND TREE RESOLUTION
// ───────────────────────────────────────────────────────────────────

describe('IO-04 named checker refusal', () => {
  function refuse(world: InstallWorld, lines: string[]) {
    return installSchedule(world.input('digest', { seams: { ...world.seams, checker: () => ({ exitCode: 1, lines }) } }));
  }

  it('names the one invariant that failed this bot', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: apps-unknown-server: bots/digest/BOT.md: unknown server']);
    expect(result).toMatchObject({ ok: false, reason: 'apps-unknown-server', detail: 'bots/digest/BOT.md: unknown server' });
  });

  it('keeps checker-failed when two invariants fail this bot', () => {
    const world = installWorld();
    const result = refuse(world, [
      'FAIL: apps-unknown-server: bots/digest/BOT.md: unknown server',
      'FAIL: executor-kind-unknown: bots/digest/BOT.md: unknown kind',
    ]);
    expect(result).toMatchObject({ ok: false, reason: 'checker-failed' });
  });

  it('keeps checker-failed when the one failure names another bot', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: apps-unknown-server: bots/notes/BOT.md: unknown server']);
    expect(result).toMatchObject({ ok: false, reason: 'checker-failed' });
  });

  it('names a dotted parse invariant', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: definition.unknown-key: bots/digest/BOT.md: unknown-key (bogusKey)']);
    expect(result).toMatchObject({ ok: false, reason: 'definition.unknown-key', detail: 'bots/digest/BOT.md: unknown-key (bogusKey)' });
  });

  it('names an invariant the checker prints with the bare bot id', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: skills-unknown: digest: x']);
    expect(result).toMatchObject({ ok: false, reason: 'skills-unknown', detail: 'digest: x' });
  });

  it('keeps checker-failed when a bare-id line is a second invariant', () => {
    const world = installWorld();
    const result = refuse(world, [
      'FAIL: apps-unknown-server: bots/digest/BOT.md: unknown server',
      'FAIL: skills-unknown: digest: x',
    ]);
    expect(result).toMatchObject({ ok: false, reason: 'checker-failed' });
  });

  it('joins every line of the one invariant into the detail', () => {
    const world = installWorld();
    const result = refuse(world, [
      'FAIL: apps-unknown-server: bots/digest/BOT.md: notse',
      'FAIL: apps-unknown-server: bots/digest/BOT.md: serach',
    ]);
    expect(result).toMatchObject({ ok: false, reason: 'apps-unknown-server', detail: 'bots/digest/BOT.md: notse; bots/digest/BOT.md: serach' });
  });

  it('names an invariant whose id holds a capital letter', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: budget.timeoutSeconds-out-of-bounds: bots/digest/BOT.md: too big']);
    expect(result).toMatchObject({ ok: false, reason: 'budget.timeoutSeconds-out-of-bounds', detail: 'bots/digest/BOT.md: too big' });
  });

  it('names an invariant whose id holds an underscore', () => {
    const world = installWorld();
    const result = refuse(world, ['FAIL: definition.spec_folder-invalid: bots/digest/BOT.md: spec_folder-invalid (expected a non-empty string)']);
    expect(result).toMatchObject({ ok: false, reason: 'definition.spec_folder-invalid', detail: 'bots/digest/BOT.md: spec_folder-invalid (expected a non-empty string)' });
  });
});

describe('IO-05 skilled tree resolution', () => {
  it('takes the flag over the configured key', () => {
    expect(resolveSkilledTree({ flag: '/trees/flag', configured: '/trees/config', fallback: '/trees/default' })).toEqual({ path: '/trees/flag', source: 'flag' });
  });

  it('takes the configured key when no flag is given', () => {
    expect(resolveSkilledTree({ flag: null, configured: '/trees/config', fallback: '/trees/default' })).toEqual({ path: '/trees/config', source: 'config' });
  });

  it('falls back when neither is set', () => {
    expect(resolveSkilledTree({ fallback: '/trees/default' })).toEqual({ path: '/trees/default', source: 'default' });
  });

  it('refuses a missing tree with the path tried and the fix', () => {
    const world = installWorld();
    const missing = join(tempDir('bots-missing-tree-'), 'gone');
    const result = installSchedule(world.input('digest', { skilledTree: missing }));
    expect(result).toMatchObject({ ok: false, reason: 'skilled-tree-refused' });
    expect(!result.ok && result.detail).toContain(missing);
    expect(!result.ok && result.detail).toContain('skilledTree');
  });

  it('runs under the keyed tree when no flag is given', () => {
    const world = botWorld();
    const keyed = tempSkilledTree(true);
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), JSON.stringify({ identity: IDENTITY, skilledTree: keyed }));
    const run = spawnSync(process.execPath, [BOTS_CLI, 'run', 'manual-ok', '--repo', world.checkoutRoot], {
      cwd: world.checkoutRoot,
      env: world.env,
      encoding: 'utf8',
      timeout: 60_000,
    });
    expect(run.status, run.stderr).toBe(0);
    expect(filesUnder(runRoot(keyed)).length).toBeGreaterThan(0);
    expect(filesUnder(runRoot(world.skilledTree))).toEqual([]);
  }, 120_000);

  it('runs under the flag tree when both the key and the flag are set', () => {
    const world = botWorld();
    const keyed = tempSkilledTree(true);
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), JSON.stringify({ identity: IDENTITY, skilledTree: keyed }));
    const run = spawnSync(process.execPath, [BOTS_CLI, 'run', 'manual-ok', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      cwd: world.checkoutRoot,
      env: world.env,
      encoding: 'utf8',
      timeout: 60_000,
    });
    expect(run.status, run.stderr).toBe(0);
    expect(filesUnder(runRoot(world.skilledTree)).length).toBeGreaterThan(0);
    expect(filesUnder(runRoot(keyed))).toEqual([]);
  }, 120_000);

  it('refuses an unresolved runner with the path tried and the fix', () => {
    const checkoutRoot = tempRepo();
    // A checkout that already holds .skilled keeps the world from building a runner tree.
    mkdirSync(join(checkoutRoot, '.skilled'), { recursive: true });
    const world = installWorld({ checkoutRoot });
    const result = installSchedule(world.input('digest'));
    expect(result).toMatchObject({ ok: false, reason: 'runner-unresolved' });
    expect(!result.ok && result.detail).toBe(
      `${join(checkoutRoot, '.skilled', 'bin', 'bots.cjs')} is missing; install Skilled in that checkout or link its .skilled folder, then run this again`,
    );
  });
});

describe('IO-13 a channel listener installs as a kept-alive job', () => {
  it('renders a held job that runs channel listen and is kept alive, records it under its own key, and uninstall removes it', () => {
    const world = installWorld();
    const label = buildListenLabel(IDENTITY, 'telegram');
    if (!label.ok) throw new Error(label.reason);

    const report = mustInstall(world, 'listen:telegram');
    expect(report.labels).toEqual([label.value]);
    expect(report.hold).toBe('first-install');
    expect(report.check).toMatchObject({ botId: 'listen:telegram', status: 'ok' });

    const job = plistJson(report.plistPaths[0] as string);
    expect(job.Label).toBe(label.value);
    expect(job.KeepAlive).toBe(true);
    expect(job.RunAtLoad).toBe(true);
    expect(job.ThrottleInterval).toBe(LISTEN_THROTTLE_SECONDS);
    expect(LISTEN_THROTTLE_SECONDS).toBe(60);
    expect(job.StartInterval).toBeUndefined();
    expect(job.StartCalendarInterval).toBeUndefined();
    const args = job.ProgramArguments as string[];
    expect(args.slice(2, 5)).toEqual(['channel', 'listen', 'telegram']);
    expect(args[args.indexOf('--repo') + 1]).toBe(world.checkoutRoot);
    expect(args).toContain('--skilled-tree');

    const record = readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram');
    expect(record).toMatchObject({ agent: 'listen', botId: 'listen:telegram', labels: [label.value], schedule: null });
    expect(existsSync(join(identityStatePaths(world.stateRoot, IDENTITY).installs, 'listen.telegram.json'))).toBe(true);

    const removed = uninstallSchedule(world.input('listen:telegram'));
    if (!removed.ok) throw new Error(`${removed.reason}: ${removed.detail ?? ''}`);
    expect(removed.value.removed).toEqual([label.value]);
    expect(existsSync(report.plistPaths[0] as string)).toBe(false);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')).toBeNull();
  });

  it('names its check row by its id, and its job pins only the state home, state root, identity and operator', () => {
    const world = installWorld();
    const report = mustInstall(world, 'listen:telegram', { fullAccess: true });

    const rows = checkInstalls({ stateRoot: world.stateRoot, identity: IDENTITY, agentsDir: world.agentsDir }).map((row) => row.botId);
    expect(rows).toContain('listen:telegram');
    expect(rows).not.toContain('listen.telegram');

    const operator = osActor();
    const environment = plistJson(report.plistPaths[0] as string).EnvironmentVariables as Record<string, string>;
    const expectedKeys = ['XDG_STATE_HOME', PINNED_STATE_ROOT_ENV, PINNED_IDENTITY_ENV, ...(operator === null ? [] : [PINNED_OPERATOR_ENV])];
    expect(Object.keys(environment).sort()).toEqual([...expectedKeys].sort());
    expect(environment[PINNED_STATE_ROOT_ENV]).toBe(world.stateRoot);
    expect(environment[PINNED_IDENTITY_ENV]).toBe(IDENTITY);
    if (operator !== null) expect(environment[PINNED_OPERATOR_ENV]).toBe(operator);
    expect(environment[SCHEDULED_FIRE_ENV]).toBeUndefined();
    expect(environment[FULL_ACCESS_ENV]).toBeUndefined();
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')?.fullAccess).toBe(false);
  });

  it('enable lifts the first-install hold and disable sets the operator hold', () => {
    const world = installWorld();
    const label = buildListenLabel(IDENTITY, 'telegram');
    if (!label.ok) throw new Error(label.reason);
    mustInstall(world, 'listen:telegram');

    const enabled = enableSchedule(world.input('listen:telegram'));
    if (!enabled.ok) throw new Error(`${enabled.reason}: ${enabled.detail ?? ''}`);
    expect(enabled.value).toMatchObject({ installed: true, labels: [label.value] });
    expect(world.scheduler.disabled.get(label.value)).toBe(false);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')?.hold).toBeNull();

    const disabled = disableSchedule(world.input('listen:telegram'));
    if (!disabled.ok) throw new Error(`${disabled.reason}: ${disabled.detail ?? ''}`);
    expect(disabled.value.installed).toBe(true);
    expect(world.scheduler.disabled.get(label.value)).toBe(true);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')?.hold).toBe('operator');
  });

  it('keeps a listener job when a bot is uninstalled, because the bot sweep takes only bot labels', () => {
    const world = installWorld();
    const listener = mustInstall(world, 'listen:slack');
    mustInstall(world);
    const removed = uninstallSchedule(world.input());
    if (!removed.ok) throw new Error(`${removed.reason}: ${removed.detail ?? ''}`);
    expect(removed.value.swept).toEqual([]);
    expect(existsSync(listener.plistPaths[0] as string)).toBe(true);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:slack')).not.toBeNull();
  });

  it('refuses a channel no listener job runs and writes no job file', () => {
    const world = installWorld();
    const refused = installSchedule(world.input('listen:terminal'));
    expect(refused).toMatchObject({ ok: false, reason: 'listen-channel-invalid' });
    expect(readdirSync(world.agentsDir)).toEqual([]);
  });
});

describe('CS-08 the listener, daemon and tunnel jobs install as kept-alive jobs', () => {
  /** A file in a temp folder with the executable bit set. No test ever runs it. */
  function fakeTool(name: string): string {
    const path = join(tempDir('bots-tool-'), name);
    writeFileSync(path, '#!/bin/sh\nexit 0\n');
    chmodSync(path, 0o755);
    return path;
  }

  it('installs listen:telegram and daemon:signal held, the daemon on 127.0.0.1:8080 with no account argument', () => {
    const world = installWorld();
    const tool = fakeTool('signal-cli');
    const label = buildDaemonLabel(IDENTITY, 'signal');
    if (!label.ok) throw new Error(label.reason);

    mustInstall(world, 'listen:telegram');
    const daemon = mustInstall(world, 'daemon:signal', { toolPath: tool });
    expect(daemon.hold).toBe('first-install');
    expect(daemon.labels).toEqual([label.value]);

    const parsed = parseLabel(label.value);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value).toMatchObject({ kind: 'daemon', channel: 'signal' });

    const jobPath = daemon.plistPaths[0] as string;
    const job = plistJson(jobPath);
    expect(job.ProgramArguments).toEqual([tool, 'daemon', '--http', '127.0.0.1:8080']);
    expect(job.ProgramArguments as string[]).not.toContain('-a');
    expect(job.KeepAlive).toBe(true);
    expect(job.RunAtLoad).toBe(true);
    expect(job.ThrottleInterval).toBe(SERVICE_THROTTLE_SECONDS);
    expect(SERVICE_THROTTLE_SECONDS).toBe(60);
    expect(readFileSync(jobPath, 'utf8')).not.toContain('0.0.0.0');

    expect(readInstallRecord(world.stateRoot, IDENTITY, 'daemon:signal')).toMatchObject({
      agent: 'daemon',
      botId: 'daemon:signal',
      executor: { kind: 'signal-cli', path: tool },
    });
    expect(existsSync(join(identityStatePaths(world.stateRoot, IDENTITY).installs, 'daemon.signal.json'))).toBe(true);
    expect(world.scheduler.verbs()).toEqual(expect.arrayContaining(['disable', 'bootstrap']));
  });

  it('runs a quick tunnel to http://127.0.0.1:8787 and a named tunnel by name, never with a token', () => {
    const quickWorld = installWorld();
    const quickTool = fakeTool('cloudflared');
    const quick = mustInstall(quickWorld, 'tunnel:whatsapp', { toolPath: quickTool, tunnel: { kind: 'quick' } });
    const quickPath = quick.plistPaths[0] as string;
    expect(plistJson(quickPath).ProgramArguments).toEqual([quickTool, 'tunnel', '--url', 'http://127.0.0.1:8787']);
    expect(readFileSync(quickPath, 'utf8')).not.toContain('--token');
    expect(readInstallRecord(quickWorld.stateRoot, IDENTITY, 'tunnel:whatsapp')).toMatchObject({
      agent: 'tunnel',
      executor: { kind: 'cloudflared', path: quickTool },
      tunnel: { kind: 'quick' },
    });

    const namedWorld = installWorld();
    const namedTool = fakeTool('cloudflared');
    const namedSpec: TunnelSpec = { kind: 'named', name: 'skilled-bots' };
    const named = mustInstall(namedWorld, 'tunnel:whatsapp', { toolPath: namedTool, tunnel: namedSpec });
    const namedPath = named.plistPaths[0] as string;
    expect(plistJson(namedPath).ProgramArguments).toEqual([namedTool, 'tunnel', 'run', 'skilled-bots']);
    expect(readFileSync(namedPath, 'utf8')).not.toContain('--token');
    expect(readInstallRecord(namedWorld.stateRoot, IDENTITY, 'tunnel:whatsapp')).toMatchObject({
      agent: 'tunnel',
      botId: 'tunnel:whatsapp',
      tunnel: namedSpec,
    });

    const label = buildTunnelLabel(IDENTITY, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    expect(quick.labels).toEqual([label.value]);
  });

  it('refuses a service job with no tool path or no valid tunnel and writes no job file', () => {
    const world = installWorld();
    const tool = fakeTool('cloudflared');
    // A PATH holding no host tool, so the refusal is the missing tool and not this machine's PATH.
    const bare = { env: { ...world.env, PATH: tempDir('bots-bin-') } };

    expect(installSchedule(world.input('daemon:signal', bare))).toMatchObject({ ok: false, reason: 'tool-path-invalid' });
    expect(installSchedule(world.input('daemon:signal', { toolPath: 'signal-cli' }))).toMatchObject({ ok: false, reason: 'tool-path-invalid' });
    expect(installSchedule(world.input('tunnel:whatsapp', { toolPath: tool }))).toMatchObject({ ok: false, reason: 'tunnel-kind-invalid' });
    expect(installSchedule(world.input('tunnel:whatsapp', { toolPath: tool, tunnel: { kind: 'named', name: 'bad name' } }))).toMatchObject({ ok: false, reason: 'tunnel-kind-invalid' });

    const written = existsSync(world.agentsDir) ? readdirSync(world.agentsDir) : [];
    expect(written.filter((name) => name.includes('daemon-') || name.includes('tunnel-'))).toEqual([]);
  });

  it('installs the Signal daemon with the signal-cli found on PATH when no tool path is given', () => {
    const world = installWorld();
    const tool = fakeTool('signal-cli');

    const installed = installSchedule(world.input('daemon:signal', { env: { ...world.env, PATH: dirname(tool) } }));

    if (!installed.ok) throw new Error(`${installed.reason}: ${installed.detail ?? ''}`);
    expect(installed.value.record.executor?.path).toBe(tool);
  });

  it('reinstalls the tunnel with the kind its last install recorded', () => {
    const world = installWorld();
    const tool = fakeTool('cloudflared');
    const env = { ...world.env, PATH: dirname(tool) };
    mustInstall(world, 'tunnel:whatsapp', { env, tunnel: { kind: 'quick' } });

    const again = installSchedule(world.input('tunnel:whatsapp', { env }));

    if (!again.ok) throw new Error(`${again.reason}: ${again.detail ?? ''}`);
    expect(again.value.record.tunnel).toEqual({ kind: 'quick' });
  });

  it('refuses a tunnel with no recorded kind and names setup', () => {
    const world = installWorld();
    const tool = fakeTool('cloudflared');

    const refused = installSchedule(world.input('tunnel:whatsapp', { env: { ...world.env, PATH: dirname(tool) } }));

    if (refused.ok) throw new Error('expected the install to refuse');
    expect(refused.reason).toBe('tunnel-kind-invalid');
    expect(refused.detail).toContain('bots channel setup whatsapp');
  });

  it('keeps the service jobs when a bot is uninstalled and removes each by its own id', () => {
    const world = installWorld();
    const signalTool = fakeTool('signal-cli');
    const tunnelTool = fakeTool('cloudflared');
    const daemon = mustInstall(world, 'daemon:signal', { toolPath: signalTool });
    const tunnel = mustInstall(world, 'tunnel:whatsapp', { toolPath: tunnelTool, tunnel: { kind: 'quick' } });
    mustInstall(world);

    const bot = uninstallSchedule(world.input());
    if (!bot.ok) throw new Error(`${bot.reason}: ${bot.detail ?? ''}`);
    expect(existsSync(daemon.plistPaths[0] as string)).toBe(true);
    expect(existsSync(tunnel.plistPaths[0] as string)).toBe(true);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'daemon:signal')).not.toBeNull();
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'tunnel:whatsapp')).not.toBeNull();

    const removedDaemon = uninstallSchedule(world.input('daemon:signal'));
    if (!removedDaemon.ok) throw new Error(`${removedDaemon.reason}: ${removedDaemon.detail ?? ''}`);
    expect(removedDaemon.value.removed).toEqual(daemon.labels);
    expect(existsSync(daemon.plistPaths[0] as string)).toBe(false);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'daemon:signal')).toBeNull();

    const removedTunnel = uninstallSchedule(world.input('tunnel:whatsapp'));
    if (!removedTunnel.ok) throw new Error(`${removedTunnel.reason}: ${removedTunnel.detail ?? ''}`);
    expect(removedTunnel.value.removed).toEqual(tunnel.labels);
    expect(existsSync(tunnel.plistPaths[0] as string)).toBe(false);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'tunnel:whatsapp')).toBeNull();
  });

  it('reads executor-missing once the pinned tool is gone', () => {
    const world = installWorld();
    const tool = fakeTool('signal-cli');
    mustInstall(world, 'daemon:signal', { toolPath: tool });
    rmSync(tool);

    const row = checkInstalls({ stateRoot: world.stateRoot, identity: IDENTITY, agentsDir: world.agentsDir }).find((entry) => entry.botId === 'daemon:signal');
    expect(row).toMatchObject({ botId: 'daemon:signal', status: 'needs-reinstall' });
    expect(row?.reasons).toContain('executor-missing');
  });

  /**
   * A setup run over fakes only.
   *
   * The terminal is scripted, the clock is fake and the network answers a fixed
   * set of provider replies, so a run reaches no prompt, no sleep and no
   * provider. The jobs come from the real installer into this world's temp
   * agents folder and its fake scheduler, so a case proves the job a yes
   * installs without loading anything on the host.
   */
  function setupOptions(
    world: InstallWorld,
    channel: ConfiguredChannel,
    events: string[],
    answers: boolean[],
    extra: Partial<ChannelSetupOptions> = {},
  ): ChannelSetupOptions {
    const bin = tempDir('bots-bin-');
    const clock = { now: Date.parse('2026-12-01T00:00:00.000Z') };
    const reply = (body: unknown): Response =>
      new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } });
    const fetchImpl = (async (input: string | URL | Request): Promise<Response> => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (url.includes('/getMe')) return reply({ ok: true, result: { username: 'acme_bot' } });
      if (url.includes('/deleteWebhook')) return reply({ ok: true, result: true });
      if (url.includes('/api/v1/check')) return reply({});
      // The WhatsApp handshake is the one call with no recorded reply, so the run stops there, after the jobs.
      throw new TypeError('fetch failed');
    }) as typeof globalThis.fetch;

    return {
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      checkoutRoot: world.checkoutRoot,
      channel,
      actor: 'alice',
      secretStore: 'file',
      // The store resolves a keychain program from this PATH, and this folder holds none,
      // so no case reaches the host keychain even from a machine that has one.
      secretOptions: { env: { PATH: bin } },
      io: {
        out: (line) => {
          events.push(`out:${line}`);
        },
        confirm: async (commands) => {
          events.push(`confirm:${commands.join(' && ')}`);
          return answers.shift() ?? false;
        },
        promptSecret: async (name) => `planted-${name}`,
        runInteractive: () => 0,
      },
      host: {
        env: { PATH: bin },
        run: () => ({ status: 0, stdout: '', stderr: '' }),
        now: () => new Date(clock.now),
        sleep: async (ms) => {
          clock.now += ms;
        },
        randomHex: (bytes) => 'ab'.repeat(bytes),
        fetch: fetchImpl,
      },
      jobs: installerJobs({
        checkoutRoot: world.checkoutRoot,
        skilledTree: world.skilledTree,
        stateRoot: world.stateRoot,
        identity: IDENTITY,
        env: world.env,
        seams: world.seams,
      }),
      ...extra,
    };
  }

  /** An executable stub named `name` in the setup host's own PATH folder, so a tool step finds it and no test ever runs it. */
  function plantTool(options: ChannelSetupOptions, name: string): string {
    const bin = options.host.env.PATH;
    if (bin === undefined) throw new Error('the setup host has no PATH');
    const path = join(bin, name);
    writeFileSync(path, '#!/bin/sh\nexit 0\n');
    chmodSync(path, 0o755);
    return path;
  }

  it('installs listen:telegram through the installer after a yes', async () => {
    const world = installWorld();
    const label = buildListenLabel(IDENTITY, 'telegram');
    if (!label.ok) throw new Error(label.reason);

    const outcome = await setupChannel(setupOptions(world, 'telegram', [], [true, true]));

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(existsSync(join(world.agentsDir, `${label.value}.plist`))).toBe(true);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')).not.toBeNull();
    expect(world.scheduler.verbs()).toEqual(expect.arrayContaining(['bootstrap', 'enable']));
  });

  it('installs daemon:signal after a yes, with the pinned signal-cli on 127.0.0.1:8080', async () => {
    const world = installWorld();
    const label = buildDaemonLabel(IDENTITY, 'signal');
    if (!label.ok) throw new Error(label.reason);
    const options = setupOptions(world, 'signal', [], [true, true, true]);
    const tool = plantTool(options, 'signal-cli');

    const outcome = await setupChannel(options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });
    const jobPath = join(world.agentsDir, `${label.value}.plist`);
    expect(existsSync(jobPath)).toBe(true);
    expect(plistJson(jobPath).ProgramArguments).toEqual([tool, 'daemon', '--http', '127.0.0.1:8080']);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:signal')).not.toBeNull();
  });

  it('prints the quick tunnel warning before the tunnel job is installed', async () => {
    const world = installWorld();
    const label = buildTunnelLabel(IDENTITY, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    const events: string[] = [];
    const options = setupOptions(world, 'whatsapp', events, [true, true, true], { tunnel: 'quick' });
    const tool = plantTool(options, 'cloudflared');

    const outcome = await setupChannel(options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'handshake' });
    const warning = events.indexOf(
      'out:bots: warning: a quick tunnel gets a new hostname on every start, so the Meta callback URL breaks after a restart; a named tunnel keeps it',
    );
    const confirmed = events.findIndex((event) => event.startsWith('confirm:') && event.includes('tunnel:whatsapp'));
    expect(warning).toBeGreaterThanOrEqual(0);
    expect(confirmed).toBeGreaterThan(warning);

    const jobPath = join(world.agentsDir, `${label.value}.plist`);
    expect(existsSync(jobPath)).toBe(true);
    expect(plistJson(jobPath).ProgramArguments).toEqual([tool, 'tunnel', '--url', 'http://127.0.0.1:8787']);
  });

  it('prints the own tunnel warning and installs no tunnel job', async () => {
    const world = installWorld();
    const events: string[] = [];
    const options = setupOptions(world, 'whatsapp', events, [true, true], { tunnel: 'own', hostname: 'bots.example.com' });
    plantTool(options, 'cloudflared');

    const outcome = await setupChannel(options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'handshake' });
    const warning = events.indexOf(
      'out:bots: warning: an own tunnel is yours to keep running; setup installs no tunnel job and checks only the handshake',
    );
    const confirmed = events.findIndex((event) => event.startsWith('confirm:') && event.includes('listen:whatsapp'));
    expect(warning).toBeGreaterThanOrEqual(0);
    expect(confirmed).toBeGreaterThan(warning);

    const written = existsSync(world.agentsDir) ? readdirSync(world.agentsDir) : [];
    expect(written.filter((name) => name.includes('tunnel-'))).toEqual([]);
  });

  it('installs no job on any answer but yes', async () => {
    const world = installWorld();

    const outcome = await setupChannel(setupOptions(world, 'telegram', [], [true, false]));

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'job:listen:telegram' });
    const written = existsSync(world.agentsDir) ? readdirSync(world.agentsDir) : [];
    expect(written.filter((name) => name.endsWith('.plist'))).toEqual([]);
    expect(world.scheduler.verbs()).not.toContain('bootstrap');
  });

  it('reads a held job as not installed', () => {
    const world = installWorld();
    const held = installSchedule(world.input('listen:telegram'));
    if (!held.ok) throw new Error(`${held.reason}: ${held.detail ?? ''}`);
    expect(held.value.hold).toBe('first-install');

    const jobs = installerJobs({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      env: world.env,
      seams: world.seams,
    });
    expect(jobs.installed('listen:telegram')).toBe(false);

    const enabled = enableSchedule(world.input('listen:telegram'));
    if (!enabled.ok) throw new Error(`${enabled.reason}: ${enabled.detail ?? ''}`);
    expect(jobs.installed('listen:telegram')).toBe(true);
  });

  it('reads a held job as present', () => {
    const world = installWorld();
    const jobs = installerJobs({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      env: world.env,
      seams: world.seams,
    });
    expect(jobs.present?.('listen:telegram')).toBe(false);

    const held = installSchedule(world.input('listen:telegram'));
    if (!held.ok) throw new Error(`${held.reason}: ${held.detail ?? ''}`);
    expect(held.value.hold).toBe('first-install');

    expect(jobs.installed('listen:telegram')).toBe(false);
    expect(jobs.present?.('listen:telegram')).toBe(true);
    expect(jobs.present?.('listen:slack')).toBe(false);
  });

  it('uninstalls a job whose enable failed and enables it on the rerun', async () => {
    const world = installWorld();
    const label = buildListenLabel(IDENTITY, 'telegram');
    if (!label.ok) throw new Error(label.reason);
    const jobPath = join(world.agentsDir, `${label.value}.plist`);
    const installer = installerJobs({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      env: world.env,
      seams: world.seams,
    });
    // The first enable refuses and every later one is the installer's own, so the rerun proves the job was installed again.
    let enables = 0;
    const jobs: SetupJobs = {
      ...installer,
      enable: (id) => {
        enables += 1;
        if (enables === 1) return { ok: false, reason: 'install-step-failed', detail: 'forced' };
        return installer.enable(id);
      },
    };

    const failed = await setupChannel(setupOptions(world, 'telegram', [], [true, true], { jobs }));

    expect(failed).toMatchObject({ kind: 'failed', step: 'job:listen:telegram' });
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')).toBeNull();
    expect(existsSync(jobPath)).toBe(false);

    const rerun = await setupChannel(setupOptions(world, 'telegram', [], [true], { jobs }));

    expect(rerun).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'listen:telegram')?.hold).toBeNull();
  });

  it('uninstalls the tunnel job whose enable failed and enables it on the rerun', async () => {
    const world = installWorld();
    const label = buildTunnelLabel(IDENTITY, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    const jobPath = join(world.agentsDir, `${label.value}.plist`);
    const installer = installerJobs({
      checkoutRoot: world.checkoutRoot,
      skilledTree: world.skilledTree,
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      env: world.env,
      seams: world.seams,
    });
    // The first tunnel enable refuses and every later one is the installer's own, so the rerun proves the job was installed again.
    const calls: string[] = [];
    let enables = 0;
    const jobs: SetupJobs = {
      installed: (id) => {
        calls.push(`installed:${id}`);
        return installer.installed(id);
      },
      install: (id, extra) => {
        calls.push(`install:${id}`);
        return installer.install(id, extra);
      },
      enable: (id) => {
        calls.push(`enable:${id}`);
        if (id === 'tunnel:whatsapp') {
          enables += 1;
          if (enables === 1) return { ok: false, reason: 'install-step-failed', detail: 'forced' };
        }
        return installer.enable(id);
      },
      uninstall: (id) => {
        calls.push(`uninstall:${id}`);
        return installer.uninstall(id);
      },
    };

    const first = setupOptions(world, 'whatsapp', [], [true, true, true], { tunnel: 'quick', jobs });
    plantTool(first, 'cloudflared');
    const failed = await setupChannel(first);

    expect(failed).toMatchObject({ kind: 'failed', step: 'job:tunnel:whatsapp' });
    expect(calls).toContain('uninstall:tunnel:whatsapp');
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'tunnel:whatsapp')).toBeNull();
    expect(existsSync(jobPath)).toBe(false);

    const before = calls.length;
    const rerunOptions = setupOptions(world, 'whatsapp', [], [true], { tunnel: 'quick', jobs });
    plantTool(rerunOptions, 'cloudflared');
    const rerun = await setupChannel(rerunOptions);

    expect(rerun).toMatchObject({ kind: 'failed', step: 'handshake' });
    expect(calls.slice(before)).toContain('install:tunnel:whatsapp');
    expect(calls.slice(before)).toContain('enable:tunnel:whatsapp');
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'tunnel:whatsapp')?.hold).toBeNull();
  });
});

describe('IO-37 two cron starts install as one job', () => {
  const TWICE = (second: string) => ['---', 'id: digest', 'routine:', '  what: the digest', '  starts:', '    - {kind: cron, expression: "0 9 * * *"}', `    - {kind: cron, expression: "${second}"}`, '  does: tell', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Write the digest.', ''].join('\n');

  it('writes the calendar entries of both starts into the one job', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), TWICE('30 17 * * *'));
    const report = mustInstall(world);
    expect(report.plistPaths).toHaveLength(1);
    expect(plistJson(report.plistPaths[0] as string).StartCalendarInterval).toEqual([{ Hour: 9, Minute: 0 }, { Hour: 17, Minute: 30 }]);
    expect(report.record.schedule).toEqual({ expression: '0 9 * * *', expressions: ['0 9 * * *', '30 17 * * *'], scheduleIndex: 0 });
  });

  it('refuses two starts whose merged slots come closer than 15 minutes and writes no job', () => {
    const world = installWorld();
    writeFileSync(join(world.checkoutRoot, 'bots', 'digest', 'BOT.md'), TWICE('5 9 * * *'));
    const result = installSchedule(world.input());
    expect(result).toMatchObject({ ok: false, reason: 'routine-floor-15-minutes' });
    expect(existsSync(join(world.agentsDir, `${labelOf(IDENTITY, 'digest')}.plist`))).toBe(false);
  });
});

describe('WF-17 the clickup intake records the team it polls', () => {
  const POLLER = [
    '---',
    'id: poller',
    'routine:',
    '  what: review a task in code review',
    '  starts:',
    '    - {kind: event, source: clickup, events: [taskStatusUpdated]}',
    '    - {kind: cron, expression: "*/30 * * * *"}',
    '  does: act',
    'runtime: {kind: cli-codex}',
    'isolation: shared',
    'delivery: local-only',
    '---',
    'Review the task.',
    '',
  ].join('\n');

  const addPoller = (world: InstallWorld) => {
    mkdirSync(join(world.checkoutRoot, 'bots', 'poller'), { recursive: true });
    writeFileSync(join(world.checkoutRoot, 'bots', 'poller', 'BOT.md'), POLLER);
  };

  it('records the team, passes it as the last pair of the job vector and keeps it on a plain reinstall', () => {
    const world = installWorld();
    addPoller(world);

    const first = installSchedule(world.input('intake:clickup', { team: '9001' }));
    if (!first.ok) throw new Error(`${first.reason}: ${first.detail ?? ''}`);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'intake:clickup')?.team).toBe('9001');
    const args = plistJson(first.value.plistPaths[0] as string).ProgramArguments as string[];
    expect(args.slice(-2)).toEqual(['--team', '9001']);

    const again = installSchedule(world.input('intake:clickup'));
    if (!again.ok) throw new Error(`${again.reason}: ${again.detail ?? ''}`);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'intake:clickup')?.team).toBe('9001');
    expect((plistJson(again.value.plistPaths[0] as string).ProgramArguments as string[]).slice(-2)).toEqual(['--team', '9001']);
  });

  it('refuses a clickup intake with no team while a bot polls, and a team anywhere else', () => {
    const world = installWorld();
    addPoller(world);

    expect(installSchedule(world.input('intake:clickup'))).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
    expect(installSchedule(world.input('intake:linear', { team: '9001' }))).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
    expect(installSchedule(world.input('digest', { team: '9001' }))).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
    expect(installSchedule(world.input('intake:clickup', { team: '12ab' }))).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'intake:clickup')).toBeNull();
  });

  it('installs a clickup intake with no team when no bot polls, and puts no team pair in the vector', () => {
    const world = installWorld();

    const report = installSchedule(world.input('intake:clickup'));
    if (!report.ok) throw new Error(`${report.reason}: ${report.detail ?? ''}`);
    expect(readInstallRecord(world.stateRoot, IDENTITY, 'intake:clickup')?.team).toBeUndefined();
    expect(plistJson(report.value.plistPaths[0] as string).ProgramArguments as string[]).not.toContain('--team');
  });

  it('refuses a recorded team that is not digits', () => {
    const world = installWorld();
    addPoller(world);

    const first = installSchedule(world.input('intake:clickup', { team: '9001' }));
    if (!first.ok) throw new Error(first.reason);
    const path = installFile(world.stateRoot, IDENTITY, 'intake.clickup');
    writeFileSync(path, JSON.stringify({ ...JSON.parse(readFileSync(path, 'utf8')), team: '9001 --repo /tmp' }));

    expect(installSchedule(world.input('intake:clickup'))).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
  });

  it('the intake job renderer refuses a team that is not digits on its own', () => {
    const label = buildIntakeLabel(IDENTITY, 'clickup');
    if (!label.ok) throw new Error(label.reason);
    const input = {
      label: label.value,
      interpreter: process.execPath,
      runnerPath: BOTS_CLI,
      provider: 'clickup',
      port: 47800,
      checkoutRoot: tempDir('bots-intake-checkout-'),
      skilledTree: tempDir('bots-intake-tree-'),
      logPath: join(tempDir('bots-intake-log-'), 'intake.log'),
      throttleSeconds: LISTEN_THROTTLE_SECONDS,
    };

    expect(renderIntakePlist({ ...input, team: '9001' }).ok).toBe(true);
    expect(renderIntakePlist({ ...input, team: '12;x' })).toMatchObject({ ok: false, reason: 'intake-poll-team-invalid' });
  });
});
