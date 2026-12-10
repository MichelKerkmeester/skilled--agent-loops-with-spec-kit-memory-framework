// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Channel Setup Tests
// ───────────────────────────────────────────────────────────────────
//
// The channel setup verb at its three boundaries: the bar a bot run meets,
// the plan a run with no tty prints and the typed yes a host change waits for.
// Every case calls the verb body in this process with a fetch that throws,
// because a spawned CLI cannot be handed one and a real setup run would
// install a formula and a launchd job on this machine. One case runs with a
// tty and answers the typed yes with a no, so it stops at the first step.

import { createHash } from 'node:crypto';
import { chmodSync, existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, relative } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { channelSteps } from '../lib/channel-setup.js';
import { setSecret } from '../lib/secrets.js';
import { STEP_STATES } from '../lib/setup-steps.js';
import { setupFile } from '../lib/state-root.js';
import { CHANNEL_BOTS_CLI, temporaryStateRoot } from './channel-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { Mock } from 'vitest';
import type { ChannelSetupOptions } from '../lib/channel-setup.js';
import type { TemporaryStateRoot } from './channel-support.js';

// ───────────────────────────────────────────────────────────────────
// 1. THE CLI UNDER TEST
// ───────────────────────────────────────────────────────────────────

/** A stream the verb body prints on, collected into a string by the caller. */
interface Renderer {
  write(text: string): void;
}

/** What one in-process channel run reads and writes. */
interface VerbIo {
  env: NodeJS.ProcessEnv;
  stdout: Renderer;
  stderr: Renderer;
  /** False for every case but the one that answers the typed yes with a no. */
  tty: boolean;
  /** Answers the typed yes from a string, so the one tty case needs no keyboard. */
  readLine?: () => string;
  fetch: typeof globalThis.fetch;
}

/** What the verb body under test asks the terminal around the typed yes. */
interface ConfirmIo {
  stdout: Renderer;
  stderr: Renderer;
  readLine(): string;
}

/** The three entry points this suite drives, loaded from the CLI. */
interface BotsCli {
  setupBarRefusal(argv: string[], env: NodeJS.ProcessEnv): string | null;
  confirmChange(commands: string[], io: ConfirmIo): boolean;
  runChannelVerb(argv: string[], transports: Record<string, unknown>, io: VerbIo): Promise<number>;
  CHANNEL_TRANSPORTS: Record<string, unknown>;
}

/**
 * The CLI's own setup surface, loaded once.
 *
 * A spawned CLI takes its tty and its fetch from the process, so every case
 * calls the verb body here instead and hands it both.
 */
const { setupBarRefusal, confirmChange, runChannelVerb, CHANNEL_TRANSPORTS } = createRequire(import.meta.url)(
  CHANNEL_BOTS_CLI,
) as BotsCli;

/** The line the setup bar writes for every form inside a bot run. */
const SETUP_BAR_LINE = 'bots: child-write-refused: setup runs no write inside a bot run';

/** The line every setup run without a tty ends with. */
const NEEDS_TTY_LINE = 'bots: setup-needs-tty: nothing changed';

/** One line of a text report: the step id, its state and the detail when there is one. */
const STEP_LINE = new RegExp(`^[a-z:-]+ (${STEP_STATES.join('|')})(: .*)?$`);

/** The five forms of the verb a bot run meets, the --check report included. */
const SETUP_SHAPES: readonly (readonly string[])[] = [
  ['channel', 'setup', 'telegram'],
  ['channel', 'setup', 'telegram', '--check'],
  ['channel', 'setup', 'telegram', '--remove'],
  ['channel', 'setup', '--bogus'],
  ['channel', 'setup'],
];

afterEach(cleanupTemp);

// ───────────────────────────────────────────────────────────────────
// 2. RUNNING THE VERB IN PROCESS
// ───────────────────────────────────────────────────────────────────

/** What one in-process channel run exited with and printed. */
interface VerbRun {
  code: number;
  stdout: string;
  stderr: string;
  /** Every call the fake fetch received, so a case proves no provider call was made. */
  fetch: Mock<() => Promise<Response>>;
}

/** What a run is told beyond the world it runs in. */
interface RunOptions {
  /** Added to the world's own environment, for the bot child markers and the fake brew. */
  env?: NodeJS.ProcessEnv;
  /** Puts the repo option before the verb, the shape a hand-typed command has. */
  repoFirst?: boolean;
  /** True only for the case that answers the typed yes, which stops at the first step. */
  tty?: boolean;
  /** The answer the typed yes reads, so no case waits on a keyboard. */
  readLine?: () => string;
}

/**
 * A fetch that throws on any call.
 *
 * Setup reaches a provider only through the fetch it is handed, so a run that
 * reached one fails here and a call count of zero proves none did.
 */
function noNetwork(): Mock<() => Promise<Response>> {
  return vi.fn((): Promise<Response> => {
    throw new Error('a setup run reached the network');
  });
}

/**
 * Run one channel argv in this process against a world's state root.
 *
 * The verb prints only to the two strings this collects, so a case reads what
 * an operator would see without spawning a process. The tty and the reader
 * that answers the typed yes are the caller's, so the one case that reaches a
 * prompt hands both in and every other case runs with no terminal.
 */
async function channelRun(world: TemporaryStateRoot, argv: readonly string[], options: RunOptions = {}): Promise<VerbRun> {
  let stdout = '';
  let stderr = '';
  const repo = ['--repo', world.checkoutRoot];
  const argvWithRepo = options.repoFirst === true ? [...repo, ...argv] : [...argv, ...repo];
  const fetch = noNetwork();
  const code = await runChannelVerb(argvWithRepo, CHANNEL_TRANSPORTS, {
    env: { ...world.env, ...(options.env ?? {}) },
    stdout: {
      write: (text: string): void => {
        stdout += text;
      },
    },
    stderr: {
      write: (text: string): void => {
        stderr += text;
      },
    },
    tty: options.tty === true,
    readLine: options.readLine,
    fetch,
  });
  return { code, stdout, stderr, fetch };
}

/**
 * Every file under a root, as its relative path and the sha256 of its bytes.
 *
 * Two snapshots compare a whole state root byte for byte, so a case proves a
 * read-only verb wrote no file and no value changed under one that already
 * existed.
 */
function snapshot(root: string): string[] {
  const rows: string[] = [];
  for (const path of filesBelow(root)) {
    const digest = createHash('sha256').update(readFileSync(path)).digest('hex');
    rows.push(`${relative(root, path)}\t${digest}`);
  }
  return rows.sort();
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
 * The options one channel's step table reads.
 *
 * The table is only built here and never run, so every seam records nothing
 * and every command it could start answers without touching the host.
 */
function stepOptions(world: TemporaryStateRoot): ChannelSetupOptions {
  return {
    stateRoot: world.stateRoot,
    identity: world.identity,
    checkoutRoot: world.checkoutRoot,
    channel: 'telegram',
    actor: 'ada',
    io: {
      out: (): void => {},
      confirm: async (): Promise<boolean> => false,
      promptSecret: async (): Promise<string | null> => null,
      runInteractive: (): number | null => null,
    },
    host: {
      env: world.env,
      run: () => ({ status: 0, stdout: '', stderr: '' }),
      now: (): Date => new Date('2026-12-01T00:00:00.000Z'),
      sleep: async (): Promise<void> => {},
      randomHex: (bytes: number): string => 'ab'.repeat(bytes),
      fetch: async (): Promise<Response> => {
        throw new Error('a step check reached the network');
      },
    },
    jobs: {
      installed: (): boolean => false,
      install: () => ({ ok: true, value: null }),
      enable: () => ({ ok: true, value: null }),
      uninstall: () => ({ ok: true, value: null }),
    },
  };
}

/** The lines one run printed on a stream, with the trailing empty one dropped. */
function lines(printed: string): string[] {
  return printed.replace(/\n$/, '').split('\n');
}

// ───────────────────────────────────────────────────────────────────
// 3. THE BAR INSIDE A BOT RUN
// ───────────────────────────────────────────────────────────────────

describe('CS-01 bar refuses every form inside a bot run', () => {
  it('refuses all five shapes inside a bot run before any argument check', async () => {
    const world = temporaryStateRoot();
    const before = snapshot(world.root);

    for (const marker of [{ SKILLED_BOT_RUN_ID: 'x' }, { AI_SESSION_CHILD: '1' }]) {
      for (const argv of SETUP_SHAPES) {
        const run = await channelRun(world, argv, { env: marker });
        expect(run.code).toBe(2);
        expect(run.stderr).toBe(`${SETUP_BAR_LINE}\n`);
        expect(run.stdout).toBe('');
        // The bar answers before the parser, so even the unknown option costs no usage line.
        expect(run.stderr).not.toContain('usage:');
        expect(run.fetch).not.toHaveBeenCalled();
      }
    }

    expect(snapshot(world.root)).toEqual(before);
  }, 120_000);

  it('reads the leading words leniently', async () => {
    const child: NodeJS.ProcessEnv = { AI_SESSION_CHILD: '1' };

    // An option between the two words is skipped without asking whether it takes a value.
    expect(setupBarRefusal(['channel', '--json', 'setup'], child)).toBe(SETUP_BAR_LINE);
    // The bar names no bot child and no setup request for these two.
    expect(setupBarRefusal(['channel', 'setup', 'telegram'], {})).toBeNull();
    expect(setupBarRefusal(['channel', 'list'], child)).toBeNull();
    // The value of a known option is skipped with it, so the verb is still the leading word pair.
    expect(setupBarRefusal(['--repo', 'x', 'channel', '--json', 'setup'], child)).toBe(SETUP_BAR_LINE);
    // An unknown option is skipped alone, so the words after it are still read.
    expect(setupBarRefusal(['channel', '--bogus', 'setup', 'telegram'], child)).toBe(SETUP_BAR_LINE);
    // A -- ends the options the way the parser ends them, so the words after it are still read.
    expect(setupBarRefusal(['--', 'channel', 'setup', 'telegram'], child)).toBe(SETUP_BAR_LINE);
    expect(setupBarRefusal(['channel', '--', 'setup', 'telegram'], child)).toBe(SETUP_BAR_LINE);
    // A value still pending when the -- arrives is not skipped, so the words after it are still read.
    expect(setupBarRefusal(['--role', '--', 'channel', 'setup', 'telegram'], child)).toBe(SETUP_BAR_LINE);

    const world = temporaryStateRoot();
    const before = snapshot(world.root);
    for (const argv of [['channel', 'setup', 'telegram'], ['channel', 'setup', 'telegram', '--check']]) {
      const run = await channelRun(world, argv, { env: child, repoFirst: true });
      expect(run.code).toBe(2);
      expect(run.stderr).toBe(`${SETUP_BAR_LINE}\n`);
      expect(run.fetch).not.toHaveBeenCalled();
    }
    expect(snapshot(world.root)).toEqual(before);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// 4. NO TTY: THE PLAN AND NOTHING ELSE
// ───────────────────────────────────────────────────────────────────

describe('CS-01 no tty prints the plan and changes nothing', () => {
  it('prints the pending commands, exits 4 and leaves the state root byte-identical', async () => {
    const world = temporaryStateRoot();
    const before = snapshot(world.root);

    const run = await channelRun(world, ['channel', 'setup', 'telegram']);

    expect(run.code).toBe(4);
    const printed = lines(run.stdout);
    expect(printed).toContain('  bots secret set telegram');
    expect(printed.filter((line) => line.startsWith('  bots schedule install listen:telegram'))).toHaveLength(1);
    // Every plan line is one command, printed indented so a yes reads as a list.
    for (const line of printed) expect(line.startsWith('  ')).toBe(true);
    expect(run.stderr.endsWith(`${NEEDS_TTY_LINE}\n`)).toBe(true);
    expect(run.fetch).not.toHaveBeenCalled();

    expect(snapshot(world.root)).toEqual(before);
    // The setup record is the first write a real run makes, so its absence proves the plan stopped first.
    expect(existsSync(setupFile(world.stateRoot, world.identity))).toBe(false);
  }, 120_000);

  it('refuses --remove without a tty and changes nothing', async () => {
    const world = temporaryStateRoot();
    const before = snapshot(world.root);

    const run = await channelRun(world, ['channel', 'setup', 'telegram', '--remove']);

    expect(run.code).toBe(4);
    expect(run.stdout).toBe('');
    expect(run.stderr.endsWith(`${NEEDS_TTY_LINE}\n`)).toBe(true);
    expect(run.fetch).not.toHaveBeenCalled();
    expect(snapshot(world.root)).toEqual(before);
    expect(existsSync(setupFile(world.stateRoot, world.identity))).toBe(false);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// 5. THE CHECK REPORT
// ───────────────────────────────────────────────────────────────────

describe('CS-09 --check reports every step and changes nothing', () => {
  it('prints one line per step and exits 1 while a step is missing', async () => {
    const world = temporaryStateRoot();
    // A stored token is what a probe would spend, so a check that probed fails here instead of passing on an empty root.
    const stored = setSecret({
      stateRoot: world.stateRoot,
      identity: world.identity,
      name: 'telegram',
      value: 'x',
      store: 'file',
      setBy: null,
      env: { PATH: '' },
    });
    expect(stored.ok).toBe(true);
    const before = snapshot(world.root);
    const steps = channelSteps(stepOptions(world));

    const run = await channelRun(world, ['channel', 'setup', 'telegram', '--check']);

    expect(run.code).toBe(1);
    const printed = lines(run.stdout);
    expect(steps.length).toBeGreaterThan(0);
    expect(printed).toHaveLength(steps.length);
    expect(printed.map((line) => line.split(' ')[0])).toEqual(steps.map((step) => step.id));
    for (const line of printed) expect(line).toMatch(STEP_LINE);
    // The stored token is the one step that reads done, and every other step stays open, so the report refuses to call itself done.
    expect(printed.filter((line) => line.includes(' done'))).toEqual(['secret:telegram done']);
    expect(run.fetch).not.toHaveBeenCalled();
    expect(snapshot(world.root)).toEqual(before);
  }, 120_000);

  it('prints the check document with --json', async () => {
    const world = temporaryStateRoot();
    const before = snapshot(world.root);

    const run = await channelRun(world, ['channel', 'setup', 'telegram', '--check', '--json']);

    expect(run.code).toBe(1);
    const document = JSON.parse(run.stdout) as {
      version: number;
      scope: string;
      steps: Array<{ id: string; state: string; by: string | null; detail: string | null }>;
      next: string | null;
    };
    expect(document.version).toBe(1);
    expect(document.scope).toBe('channel:telegram');
    expect(document.steps).toHaveLength(6);
    for (const step of document.steps) {
      expect(Object.keys(step).sort()).toEqual(['by', 'detail', 'id', 'state']);
      expect(step.id).toMatch(/^[a-z:-]+$/);
      expect([...STEP_STATES]).toContain(step.state);
    }
    expect(document.next).toBe('bots channel setup telegram');
    expect(run.fetch).not.toHaveBeenCalled();
    expect(snapshot(world.root)).toEqual(before);
  }, 120_000);

  it('refuses a malformed hostname', async () => {
    const world = temporaryStateRoot();
    const before = snapshot(world.root);

    const run = await channelRun(world, ['channel', 'setup', 'whatsapp', '--check', '--hostname', 'bad host']);

    expect(run.stderr).toContain('hostname-invalid');
    // Refused, which is neither a passing report nor a failing step.
    expect(run.code).toBe(4);
    expect(run.stdout).toBe('');
    expect(run.fetch).not.toHaveBeenCalled();
    expect(snapshot(world.root)).toEqual(before);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// 6. THE ONE TYPED YES
// ───────────────────────────────────────────────────────────────────

describe('CS-01 consent accepts only a typed yes', () => {
  it('accepts only yes', () => {
    const commands = ['brew install cloudflared'];

    const ask = (answer: string): { passed: boolean; stdout: string; stderr: string } => {
      let stdout = '';
      let stderr = '';
      const passed = confirmChange(commands, {
        stdout: {
          write: (text: string): void => {
            stdout += text;
          },
        },
        stderr: {
          write: (text: string): void => {
            stderr += text;
          },
        },
        readLine: (): string => answer,
      });
      return { passed, stdout, stderr };
    };

    for (const answer of ['yes', ' yes ', 'yes\r']) {
      const asked = ask(answer);
      expect(asked.passed).toBe(true);
      // The commands print first, so the yes answers for exactly what a yes would run.
      expect(asked.stdout).toBe('  brew install cloudflared\n');
      expect(asked.stderr).toBe('Type yes to run them: ');
    }

    for (const answer of ['y', 'YES', '', 'no']) {
      expect(ask(answer).passed).toBe(false);
    }
  });

  it('asks the operator through the CLI and runs nothing on a no', async () => {
    const world = temporaryStateRoot();
    // The only brew this run can reach is the fake one below, and the only thing it can do is touch
    // the marker, so a run that answered its own yes leaves a trace instead of installing anything.
    const bin = tempDir('bots-bin-');
    const marker = join(tempDir('bots-marker-'), 'brew-ran');
    const brew = join(bin, 'brew');
    writeFileSync(brew, `#!/bin/sh\ntouch ${marker}\nexit 0\n`);
    chmodSync(brew, 0o755);

    const run = await channelRun(world, ['channel', 'setup', 'signal'], {
      env: { PATH: `${bin}:/usr/bin:/bin` },
      tty: true,
      readLine: () => 'no',
    });

    // The tool step comes first for signal, so a no there stops the run before any other step.
    expect(run.code).toBe(5);
    expect(run.stderr).toContain('Type yes to run them: bots: nothing changed\nbots: setup-waiting: tool:signal-cli: setup-waiting');
    expect(lines(run.stdout)).toContain('  brew install signal-cli');
    expect(run.stderr).toContain('Type yes to run them: ');
    expect(existsSync(marker)).toBe(false);
    expect(run.fetch).not.toHaveBeenCalled();
  }, 120_000);
});
