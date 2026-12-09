// ───────────────────────────────────────────────────────────────────
// MODULE: CLI UI Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// The `ui` verb only launches the screen binary, so every test proves what it
// hands that binary and what it refuses before starting one, without a cargo build.

import { spawnSync } from 'node:child_process';
import { EventEmitter } from 'node:events';
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { PAYLOAD_CONTRACT } from '../lib/contract.js';
import { BOTS_CLI } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

afterEach(cleanupTemp);

/**
 * The offer the verb makes before it refuses, loaded once from the CLI.
 *
 * A spawned CLI takes its tty and its runner from the process, so every case
 * calls the offer here and hands it both.
 */
const { uiBuildOffer } = createRequire(import.meta.url)(BOTS_CLI) as {
  uiBuildOffer(io: Record<string, unknown>): boolean;
};

interface UiRun {
  status: number | null;
  stdout: string;
  stderr: string;
}

/** A copy of the caller's environment with the two variables this verb reads removed. */
function uiEnv(extra: Record<string, string> = {}): NodeJS.ProcessEnv {
  const env: NodeJS.ProcessEnv = { ...process.env };
  delete env.BOTS_UI_BIN;
  delete env.NO_COLOR;
  return { ...env, ...extra };
}

/** Run the `ui` verb with the caller's own environment kept out of it. */
function runUi(args: string[], extra: Record<string, string> = {}): UiRun {
  const run = spawnSync(process.execPath, [BOTS_CLI, 'ui', ...args], {
    encoding: 'utf8',
    env: uiEnv(extra),
    timeout: 60_000,
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

/**
 * An executable stub standing in for the screen binary. It answers --version
 * with the contract number it was built for and records every other argument
 * beside itself, so a test reads what the verb passed without a cargo build.
 */
function stubBinary(contract: number = PAYLOAD_CONTRACT): string {
  const bin = join(tempDir('bots-ui-'), 'bots-ui');
  const argv = join(dirname(bin), 'argv.txt');
  writeFileSync(
    bin,
    [
      '#!/bin/sh',
      'if [ "$1" = "--version" ]; then',
      `  echo "bots-ui 0.1.0 contract ${contract}"`,
      '  exit 0',
      'fi',
      `: > "${argv}"`,
      'for arg in "$@"; do',
      `  printf '%s\\n' "$arg" >> "${argv}"`,
      'done',
      'exit 7',
      '',
    ].join('\n'),
  );
  chmodSync(bin, 0o755);
  return bin;
}

/** The arguments the stub recorded, or an empty list when it never started. */
function recordedArgv(bin: string): string[] {
  const file = join(dirname(bin), 'argv.txt');
  if (!existsSync(file)) return [];
  return readFileSync(file, 'utf8').split('\n').filter((line) => line !== '');
}

describe('bots ui', () => {
  it('passes the resolved repo and the skilled tree', () => {
    const bin = stubBinary();
    const repo = tempDir('bots-repo-');
    const tree = tempDir('bots-tree-');
    const run = runUi(['--repo', repo, '--skilled-tree', tree], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(7);
    expect(recordedArgv(bin)).toEqual(['--repo', repo, '--skilled-tree', tree]);
  });

  it("passes the binary's exit code through", () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-')], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(7);
  });

  it('passes --mono under NO_COLOR', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-')], {
      BOTS_UI_BIN: bin,
      NO_COLOR: '1',
    });
    expect(run.status).toBe(7);
    const argv = recordedArgv(bin);
    expect(argv).toContain('--mono');
    expect(argv).not.toContain('--ascii');
    expect(argv).not.toContain('--bell');
  });

  it('passes --ascii when asked', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--ascii'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
    const argv = recordedArgv(bin);
    expect(argv).toContain('--ascii');
    expect(argv).not.toContain('--mono');
  });

  it('passes --bell when asked', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--bell'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
    const argv = recordedArgv(bin);
    expect(argv).toContain('--bell');
    expect(argv).not.toContain('--ascii');
  });

  it('passes --bell-failed when asked, and only then', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--bell', '--bell-failed'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
    const argv = recordedArgv(bin);
    expect(argv).toContain('--bell-failed');
    const plain = stubBinary();
    runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--bell'], { BOTS_UI_BIN: plain });
    expect(recordedArgv(plain)).not.toContain('--bell-failed');
  });

  it('passes --no-motion when asked, and only then', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--no-motion'], { BOTS_UI_BIN: bin });
    expect(run.status, run.stderr).toBe(7);
    expect(recordedArgv(bin)).toContain('--no-motion');
    const plain = stubBinary();
    runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-')], { BOTS_UI_BIN: plain });
    expect(recordedArgv(plain)).not.toContain('--no-motion');
  });

  it('passes --no-mouse only when asked, and takes --mouse as the default it already is', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--no-mouse'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
    expect(recordedArgv(bin)).toContain('--no-mouse');

    const plain = stubBinary();
    const without = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-')], {
      BOTS_UI_BIN: plain,
    });
    expect(without.status).toBe(7);
    expect(recordedArgv(plain)).not.toContain('--no-mouse');
    expect(recordedArgv(plain)).not.toContain('--mouse');

    const old = stubBinary();
    const legacy = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--mouse'], {
      BOTS_UI_BIN: old,
    });
    expect(legacy.status).toBe(7);
    expect(recordedArgv(old)).not.toContain('--mouse');
    expect(recordedArgv(old)).not.toContain('--no-mouse');
  });

  it('passes --theme and its value through and refuses an unknown theme', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--theme', 'light'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
    const argv = recordedArgv(bin);
    expect(argv[argv.indexOf('--theme') + 1]).toBe('light');

    const refused = stubBinary();
    const pink = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--theme', 'pink'], {
      BOTS_UI_BIN: refused,
    });
    expect(pink.status).toBe(2);
    expect(pink.stderr).toContain('--theme takes system, dark, light, mono');
  });

  it('refuses ui-unavailable for an absent crate', () => {
    const tree = tempDir('bots-tree-');
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tree]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(`bots: ui-unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in ${tree}.`);
  });

  it('refuses ui-not-built for an absent binary', () => {
    const tree = tempDir('bots-tree-');
    mkdirSync(join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tree]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(
      `bots: ui-not-built: no bots-ui binary at ${join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'target', 'release', 'bots-ui')}.`,
    );
  });

  it('refuses ui-contract-mismatch for another contract number', () => {
    const bin = stubBinary(PAYLOAD_CONTRACT + 1);
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-')], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(4);
    expect(run.stderr).toContain('bots: ui-contract-mismatch:');
    expect(run.stderr).toContain(
      `speaks contract ${PAYLOAD_CONTRACT + 1}, this verb speaks contract ${PAYLOAD_CONTRACT}`,
    );
    expect(run.stderr).toContain('Rebuild it with cargo build --release --locked --manifest-path');
    expect(existsSync(join(dirname(bin), 'argv.txt'))).toBe(false);
  });

  it('exits 2 on an unknown option', () => {
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--bogus']);
    expect(run.status).toBe(2);
    expect(run.stderr).toContain('usage: bots');
  });
});

// A refusal that only names the missing piece leaves the reader without a next
// step, so each one also names the build command and the verbs that still work.
describe('IO-07 ui refusal fallback', () => {
  const BUILD = 'cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml';
  const FALLBACK = 'Meanwhile bots status, bots activity, bots inbox and bots routines show the same data';

  it('names the build command and the fallback verbs for ui-unavailable', () => {
    const tree = tempDir('bots-tree-');
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tree]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(BUILD);
    expect(run.stderr).toContain(FALLBACK);
  });

  it('names the locked build in the ui usage line', () => {
    const run = runUi(['--help']);
    expect(run.status).toBe(0);
    expect(run.stdout).toContain('with cargo build --release --locked,');
  });

  it('names the build command and the fallback verbs for ui-not-built', () => {
    const tree = tempDir('bots-tree-');
    mkdirSync(join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tree]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(BUILD);
    expect(run.stderr).toContain(FALLBACK);
  });
});

// The key is the second place the tree can come from, so a repository that sets
// it once does not have to repeat the flag on every screen launch.
describe('IO-05 ui reads the skilledTree key', () => {
  it('uses the key when no flag is given', () => {
    const keyed = tempDir('bots-tree-');
    mkdirSync(join(keyed, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    const repo = tempDir('bots-repo-');
    mkdirSync(join(repo, 'bots'), { recursive: true });
    writeFileSync(join(repo, 'bots', 'config.json'), JSON.stringify({ skilledTree: keyed }));
    const run = runUi(['--repo', repo]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(
      `bots: ui-not-built: no bots-ui binary at ${join(keyed, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'target', 'release', 'bots-ui')}.`,
    );
  });

  it('takes the flag over the key', () => {
    const keyed = tempDir('bots-tree-');
    mkdirSync(join(keyed, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    const repo = tempDir('bots-repo-');
    mkdirSync(join(repo, 'bots'), { recursive: true });
    writeFileSync(join(repo, 'bots', 'config.json'), JSON.stringify({ skilledTree: keyed }));
    const flagged = tempDir('bots-tree-');
    const run = runUi(['--repo', repo, '--skilled-tree', flagged]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(`bots: ui-unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in ${flagged}.`);
    expect(run.stderr).not.toContain(keyed);
  });

  it('resolves a relative key against the checkout', () => {
    const repo = tempDir('bots-repo-');
    mkdirSync(join(repo, 'tree', '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });
    mkdirSync(join(repo, 'bots'), { recursive: true });
    writeFileSync(join(repo, 'bots', 'config.json'), JSON.stringify({ skilledTree: 'tree' }));
    const run = runUi(['--repo', repo]);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain(
      `bots: ui-not-built: no bots-ui binary at ${join(repo, 'tree', '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'target', 'release', 'bots-ui')}.`,
    );
  });

  it('falls back without a config file', () => {
    const bin = stubBinary();
    const repo = tempDir('bots-repo-');
    const run = runUi(['--repo', repo], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(7);
    expect(recordedArgv(bin)).toEqual(['--repo', repo, '--skilled-tree', join(dirname(BOTS_CLI), '..', '..')]);
    expect(run.stderr).toBe('');
  });
});

interface Sink {
  text: string;
  write(chunk: string): boolean;
}

/** A stream that keeps what was written to it, so a case reads the offer's own lines. */
function sink(): Sink {
  return {
    text: '',
    write(chunk: string) {
      this.text += chunk;
      return true;
    },
  };
}

/**
 * A folder holding an executable named cargo and nothing else, so the offer
 * finds one on PATH with no real toolchain behind it. It exits 99, so a case
 * that let it run would read a status no build returns.
 */
function fakeCargo(): string {
  const dir = tempDir('bots-cargo-');
  const cargo = join(dir, 'cargo');
  writeFileSync(cargo, '#!/bin/sh\nexit 99\n');
  chmodSync(cargo, 0o755);
  return dir;
}

// The offer is the one place this verb would build, so every case proves what it
// asks and what it refuses before a cargo could start. A fake cargo on PATH is
// only ever found and never run, because the runner is a fake that records argv.
describe('FS-07 bots ui offers the cargo build at a tty and only after a typed yes', () => {
  it('a yes runs one release build with --locked and the binary is used', () => {
    const binDir = fakeCargo();
    const crate = tempDir('bots-crate-');
    const manifest = join(crate, 'Cargo.toml');
    const bin = join(crate, 'target', 'release', 'bots-ui');
    const runs: string[][] = [];
    const run = (argv: string[]): number => {
      runs.push(argv);
      mkdirSync(dirname(bin), { recursive: true });
      writeFileSync(bin, '');
      return 0;
    };
    const stdout = sink();
    const stderr = sink();

    const result = uiBuildOffer({
      bin,
      manifest,
      env: { PATH: binDir },
      tty: true,
      stdout,
      stderr,
      readLine: () => 'yes',
      run,
    });

    expect(result).toBe(true);
    expect(runs).toEqual([[join(binDir, 'cargo'), 'build', '--release', '--locked', '--manifest-path', manifest]]);
    expect(stdout.text).toContain(`  cargo build --release --locked --manifest-path ${manifest}`);
    expect(stderr.text).toContain('Type yes to run them: ');
  });

  it('a build that exits non-zero is not used even when a binary appears', () => {
    const binDir = fakeCargo();
    const crate = tempDir('bots-crate-');
    const manifest = join(crate, 'Cargo.toml');
    const bin = join(crate, 'target', 'release', 'bots-ui');
    const runs: string[][] = [];
    // The fake leaves the binary behind, so only the exit status can make the answer false.
    const run = (argv: string[]): number => {
      runs.push(argv);
      mkdirSync(dirname(bin), { recursive: true });
      writeFileSync(bin, '');
      return 1;
    };

    const result = uiBuildOffer({
      bin,
      manifest,
      env: { PATH: binDir },
      tty: true,
      stdout: sink(),
      stderr: sink(),
      readLine: () => 'yes',
      run,
    });

    expect(result).toBe(false);
    expect(runs).toHaveLength(1);
    expect(existsSync(bin)).toBe(true);
  });

  it('any answer but yes spawns no build', () => {
    const binDir = fakeCargo();
    const crate = tempDir('bots-crate-');
    const manifest = join(crate, 'Cargo.toml');
    const bin = join(crate, 'target', 'release', 'bots-ui');
    const runs: string[][] = [];
    const run = (argv: string[]): number => {
      runs.push(argv);
      return 0;
    };

    for (const answer of ['no', '', 'y', 'YES', ' yes please']) {
      const result = uiBuildOffer({
        bin,
        manifest,
        env: { PATH: binDir },
        tty: true,
        stdout: sink(),
        stderr: sink(),
        readLine: () => answer,
        run,
      });
      expect(result).toBe(false);
    }

    expect(runs).toEqual([]);
  });

  it('inside a bot run nothing is offered', () => {
    const binDir = fakeCargo();
    const crate = tempDir('bots-crate-');
    const manifest = join(crate, 'Cargo.toml');
    const bin = join(crate, 'target', 'release', 'bots-ui');
    const runs: string[][] = [];
    const run = (argv: string[]): number => {
      runs.push(argv);
      return 0;
    };
    const stdout = sink();
    const stderr = sink();

    const result = uiBuildOffer({
      bin,
      manifest,
      env: { PATH: binDir, SKILLED_BOT_RUN_ID: 'x' },
      tty: true,
      stdout,
      stderr,
      readLine: () => {
        throw new Error('the offer asked inside a bot run');
      },
      run,
    });

    expect(result).toBe(false);
    expect(runs).toEqual([]);
    expect(stdout.text).toBe('');
    expect(stderr.text).toBe('');
  });

  it('without a tty nothing is offered', () => {
    const binDir = fakeCargo();
    const crate = tempDir('bots-crate-');
    const manifest = join(crate, 'Cargo.toml');
    const bin = join(crate, 'target', 'release', 'bots-ui');
    const runs: string[][] = [];
    const run = (argv: string[]): number => {
      runs.push(argv);
      return 0;
    };
    const stdout = sink();
    const stderr = sink();

    const result = uiBuildOffer({
      bin,
      manifest,
      env: { PATH: binDir },
      tty: false,
      stdout,
      stderr,
      readLine: () => {
        throw new Error('the offer asked without a tty');
      },
      run,
    });

    expect(result).toBe(false);
    expect(runs).toEqual([]);
    expect(stdout.text).toBe('');
    expect(stderr.text).toBe('');
  });

  it('bots ui with no binary keeps ui-not-built at exit 4 without a tty and inside a bot run', () => {
    const tree = tempDir('bots-tree-');
    mkdirSync(join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui'), { recursive: true });

    const withoutTty = runUi(['--skilled-tree', tree]);
    const inBotRun = runUi(['--skilled-tree', tree], { SKILLED_BOT_RUN_ID: 'x' });

    for (const run of [withoutTty, inBotRun]) {
      expect(run.status).toBe(4);
      expect(run.stderr).toContain('bots: ui-not-built:');
      expect(run.stderr).not.toContain('Type yes');
    }
  });
});

/** The window launch and the parser, loaded from the CLI so a test hands in its own spawn. */
const { uiOpenWindow, parseArgs } = createRequire(import.meta.url)(BOTS_CLI) as {
  uiOpenWindow(io: Record<string, unknown>): Promise<number | null>;
  parseArgs(argv: string[]): { error?: string; options?: Record<string, unknown> };
};

describe('bots ui opens a window only for a named terminal', () => {
  it('takes --terminal with a known terminal or here, and refuses any other', () => {
    for (const name of ['ghostty', 'wezterm', 'kitty', 'terminal', 'here']) {
      expect(parseArgs(['ui', '--terminal', name]).options?.terminal).toBe(name);
    }
    expect(parseArgs(['ui', '--terminal', 'xterm']).error).toBe('--terminal takes ghostty, wezterm, kitty, terminal, here');
    expect(parseArgs(['ui', '--nerd-font']).options?.['nerd-font']).toBe(true);
  });

  it('passes --nerd-font through in place, and only when asked', () => {
    const bin = stubBinary();
    const args = ['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--terminal', 'here'];
    runUi(args, { BOTS_UI_BIN: bin });
    expect(recordedArgv(bin)).not.toContain('--nerd-font');
    const run = runUi([...args, '--nerd-font'], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(7);
    expect(recordedArgv(bin)).toContain('--nerd-font');
  });

  it('passes --nerd-font through to the in-place screen with no --terminal', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--nerd-font'], { BOTS_UI_BIN: bin });
    expect(run.status).toBe(7);
    expect(recordedArgv(bin)).toContain('--nerd-font');
  });

  it('runs in place without a TTY even when a terminal is named', () => {
    const bin = stubBinary();
    const run = runUi(['--repo', tempDir('bots-repo-'), '--skilled-tree', tempDir('bots-tree-'), '--terminal', 'kitty'], {
      BOTS_UI_BIN: bin,
    });
    expect(run.status).toBe(7);
  });

  /** A spawned child that starts, or fails to, and for a launcher exits with `code`. */
  function fakeChild(outcome: { error?: Error; code?: number; stderr?: string }) {
    const child = new EventEmitter() as EventEmitter & { unref(): void; unrefs: number; stderr: EventEmitter };
    child.unrefs = 0;
    child.unref = () => {
      child.unrefs += 1;
    };
    child.stderr = new EventEmitter();
    setImmediate(() => {
      if (outcome.error !== undefined) {
        child.emit('error', outcome.error);
        return;
      }
      child.emit('spawn');
      if (outcome.stderr !== undefined) child.stderr.emit('data', Buffer.from(outcome.stderr));
      if (outcome.code !== undefined) child.emit('exit', outcome.code, null);
    });
    return child;
  }

  function stderrSink() {
    return { text: '', write(chunk: string) { this.text += chunk; return true; } };
  }

  it('spawns the window detached with no shell, the marker in its env, and exits 0', async () => {
    const calls: Array<{ program: string; args: string[]; options: Record<string, unknown> }> = [];
    const child = fakeChild({});
    const spawn = (program: string, args: string[], options: Record<string, unknown>) => {
      calls.push({ program, args, options });
      return child;
    };
    const status = await uiOpenWindow({
      plan: { kind: 'window', terminal: 'kitty', launcher: false, argv: ['/Applications/kitty.app/Contents/MacOS/kitty', '-o', 'x'] },
      env: { PATH: '/bin' },
      spawn,
      stderr: stderrSink(),
    });
    expect(status).toBe(0);
    expect(calls).toHaveLength(1);
    expect(calls[0]?.program).toBe('/Applications/kitty.app/Contents/MacOS/kitty');
    expect(calls[0]?.args).toEqual(['-o', 'x']);
    expect(calls[0]?.options).toMatchObject({ detached: true, env: { PATH: '/bin', BOTS_UI_WINDOW: '1' } });
    expect(calls[0]?.options.shell).toBeUndefined();
    expect(child.unrefs).toBe(1);
  });

  it('waits for a launcher to exit 0 before it says the window opened', async () => {
    const stderr = stderrSink();
    const status = await uiOpenWindow({
      plan: { kind: 'window', terminal: 'ghostty', launcher: true, argv: ['/usr/bin/open', '-na', '/Applications/Ghostty.app'] },
      env: {},
      spawn: () => fakeChild({ code: 0 }),
      stderr,
    });
    expect(status).toBe(0);
    expect(stderr.text).toBe('');
  });

  it('exits 1 naming the launcher when it exits non-zero, so nothing claims a window opened', async () => {
    const stderr = stderrSink();
    const status = await uiOpenWindow({
      plan: { kind: 'window', terminal: 'terminal', launcher: true, argv: ['/usr/bin/osascript', '-e', 'script'] },
      env: {},
      spawn: () => fakeChild({ code: 1, stderr: 'execution error: Not authorized to send Apple events to Terminal. (-1743)\n' }),
      stderr,
    });
    expect(status).toBe(1);
    expect(stderr.text).toBe('bots: ui-window-failed: terminal did not open a window: /usr/bin/osascript exited 1: execution error: Not authorized to send Apple events to Terminal. (-1743)\n');
  });

  it('exits 1 when the terminal program cannot start', async () => {
    const stderr = stderrSink();
    const status = await uiOpenWindow({
      plan: { kind: 'window', terminal: 'kitty', launcher: false, argv: ['/Applications/kitty.app/Contents/MacOS/kitty'] },
      env: {},
      spawn: () => fakeChild({ error: Object.assign(new Error('spawn /Applications/kitty.app/Contents/MacOS/kitty ENOENT'), { code: 'ENOENT' }) }),
      stderr,
    });
    expect(status).toBe(1);
    expect(stderr.text).toBe('bots: ui-window-failed: kitty did not start: spawn /Applications/kitty.app/Contents/MacOS/kitty ENOENT\n');
  });

  it('exits 2 naming the terminals found when the named one is not installed', async () => {
    const stderr = stderrSink();
    const status = await uiOpenWindow({
      plan: { kind: 'not-installed', terminal: 'kitty', found: ['ghostty', 'terminal'] },
      env: {},
      spawn: () => {
        throw new Error('no spawn expected');
      },
      stderr,
    });
    expect(status).toBe(2);
    expect(stderr.text).toBe('bots: ui-terminal-missing: kitty is not installed; found ghostty, terminal\n');
  });

  it('hands an in-place plan back to the caller', async () => {
    expect(await uiOpenWindow({ plan: { kind: 'in-place', reason: 'no TTY' }, env: {}, spawn: () => undefined, stderr: { write: () => true } })).toBeNull();
  });
});
