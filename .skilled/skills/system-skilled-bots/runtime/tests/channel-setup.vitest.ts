// ───────────────────────────────────────────────────────────────────
// MODULE: Channel Setup Tests
// ───────────────────────────────────────────────────────────────────
//
// Every case runs in a temp state root with fake io, a fake fetch and a fake
// job installer, so no test runs brew, launchctl, signal-cli or cloudflared
// or reaches a provider. The shipped manifest and the step sheets are read
// straight off disk, because the setup text an operator pastes comes from
// these files and nothing else.

import { chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { parse as parseYaml } from 'yaml';

import { LINK_CODE_TTL_MS, pairChat, readLinks } from '../lib/channel-link.js';
import { acquireListenLease, readChannelConfig } from '../lib/channel.js';
import { channelScope, checkChannel, planChannel, removeChannel, setupChannel } from '../lib/channel-setup.js';
import { buildTunnelLabel } from '../lib/label.js';
import { readSecretsIndex, resolveSecret, setSecret } from '../lib/secrets.js';
import { outcomeExit, readSetupRecord, SETUP_EXIT } from '../lib/setup-steps.js';
import { identityStatePaths, installFile, setupFile } from '../lib/state-root.js';
import { filesUnder } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { ChannelSetupOptions } from '../lib/channel-setup.js';
import type { ConfiguredChannel } from '../lib/channel.js';

const ASSETS = resolve(import.meta.dirname, '..', '..', 'assets', 'channels');
const MANIFEST = resolve(ASSETS, 'slack-app-manifest.yaml');
const SLACK_SOURCE = resolve(import.meta.dirname, '..', 'lib', 'channel-slack.ts');
/** The line setup prints with the prefilled Slack app create link, up to the encoded manifest it carries. */
const CREATE_LINK = 'bots: create the Slack app from this link: https://api.slack.com/apps?new_app=1&manifest_yaml=';

/**
 * The bot scope each Slack method needs. apps.connections.open runs on the
 * app-level token, whose connections:write scope the operator grants when
 * generating that token, so it needs no bot scope.
 */
const METHOD_SCOPES: Readonly<Record<string, readonly string[]>> = {
  'auth.test': [],
  'apps.connections.open': [],
  'chat.postMessage': ['chat:write'],
  'chat.update': ['chat:write'],
};

/** One method of the transport's own call sites, so a new one fails the manifest check until its scope is granted. */
const CALL_SITE = /\bcall\(\s*'([a-z]+(?:\.[A-Za-z]+)+)'/g;

/** The manifest fields the tests read. */
interface SlackManifest {
  features?: { app_home?: { messages_tab_enabled?: boolean } };
  oauth_config?: { scopes?: { bot?: string[] } };
  settings?: {
    socket_mode_enabled?: boolean;
    interactivity?: { is_enabled?: boolean };
    event_subscriptions?: { bot_events?: string[] };
  };
}

/** The shipped manifest, parsed as the app create page reads it. */
function slackManifest(): SlackManifest {
  return parseYaml(readFileSync(MANIFEST, 'utf8')) as SlackManifest;
}

/** The bot scopes the shipped manifest grants, or none when it grants none. */
function botScopes(): string[] {
  return slackManifest().oauth_config?.scopes?.bot ?? [];
}

/**
 * The lines setup prints from one channel's sheet: every non-empty line under
 * its `## Manual steps` heading, up to the next heading.
 */
function manualSteps(channel: ConfiguredChannel): string[] {
  const lines = readFileSync(resolve(ASSETS, `${channel}.md`), 'utf8').split(/\r?\n/);
  const heading = lines.findIndex((line) => line.startsWith('## Manual steps'));
  if (heading < 0) return [];
  const section: string[] = [];
  for (const line of lines.slice(heading + 1)) {
    if (line.startsWith('## ')) break;
    if (line.trim() !== '') section.push(line);
  }
  return section;
}

// ───────────────────────────────────────────────────────────────────
// SETUP WORLD
// ───────────────────────────────────────────────────────────────────

/** The recorded provider replies the setup cases replay, each a status with its body. */
const FIXTURES = resolve(import.meta.dirname, 'fixtures', 'channel-setup');

/** One recorded reply: a status with its body, or a rejection so a failed call is replayable. */
type Reply = { status: number; body: unknown } | 'throw';

/** One recorded reply, parsed, so a case replays the provider's own bytes. */
function fixture(name: string): Reply {
  return JSON.parse(readFileSync(resolve(FIXTURES, `${name}.json`), 'utf8')) as Reply;
}

/** Everything one setup run reads and records: what the terminal was asked and what the provider replied. */
interface SetupWorld {
  options: ChannelSetupOptions;
  out: string[];
  confirms: string[][];
  prompts: string[];
  interactive: string[][];
  runs: string[][];
  jobCalls: string[];
  installed: Set<string>;
  fetchUrls: string[];
  replies: Record<string, Reply>;
  answers: { confirm: boolean[]; secrets: Array<string | null> };
  clock: { now: number };
  onSleep: (() => void) | null;
  binDir: string;
  stateRoot: string;
}

/**
 * A setup run over fakes only: a temp state root, a scripted terminal, a
 * recording host and recorded provider replies, so a case drives the real
 * step table without prompting, installing, sleeping or reaching a network.
 *
 * Every fake reads the world's own fields, so a case that scripts new replies
 * between two runs of the same world changes what the rerun probes.
 */
function setupWorld(
  channel: ConfiguredChannel,
  extra: Partial<ChannelSetupOptions> = {},
  stateRoot = tempDir('bots-setup-'),
): SetupWorld {
  const binDir = tempDir('bots-bin-');

  const fetchImpl = (async (input: string | URL | Request): Promise<Response> => {
    const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
    const shown = url.split('?')[0];
    world.fetchUrls.push(shown);
    const key = Object.keys(world.replies).find((fragment) => url.includes(fragment));
    if (key === undefined) throw new Error(`unexpected fetch: ${shown}`);
    const reply = world.replies[key];
    if (reply === 'throw') throw new TypeError('fetch failed');
    return new Response(JSON.stringify(reply.body), {
      status: reply.status,
      headers: { 'content-type': 'application/json' },
    });
  }) as typeof globalThis.fetch;

  const options: ChannelSetupOptions = {
    stateRoot,
    identity: 'acme/widgets',
    checkoutRoot: tempDir('bots-checkout-'),
    channel,
    actor: 'alice',
    secretStore: 'file',
    // The store resolves a keychain program from this PATH, and this folder holds none,
    // so no case reaches the host keychain even from a machine that has one.
    secretOptions: { env: { PATH: binDir } },
    io: {
      out: (line) => {
        world.out.push(line);
      },
      confirm: async (commands) => {
        world.confirms.push(commands);
        return world.answers.confirm.shift() ?? false;
      },
      promptSecret: async (name) => {
        world.prompts.push(name);
        return world.answers.secrets.shift() ?? null;
      },
      runInteractive: (argv) => {
        world.interactive.push(argv);
        return 0;
      },
    },
    host: {
      env: { PATH: binDir },
      run: (argv) => {
        world.runs.push(argv);
        return { status: 0, stdout: '', stderr: '' };
      },
      now: () => new Date(world.clock.now),
      sleep: async (ms) => {
        world.clock.now += ms;
        if (world.onSleep !== null) world.onSleep();
      },
      randomHex: (bytes) => 'ab'.repeat(bytes),
      fetch: fetchImpl,
    },
    jobs: {
      installed: (id) => world.installed.has(id),
      install: (id) => {
        world.jobCalls.push(`install:${id}`);
        world.installed.add(id);
        return { ok: true, value: null };
      },
      enable: (id) => {
        world.jobCalls.push(`enable:${id}`);
        return { ok: true, value: null };
      },
      uninstall: (id) => {
        world.jobCalls.push(`uninstall:${id}`);
        world.installed.delete(id);
        return { ok: true, value: null };
      },
    },
    ...extra,
  };

  const world: SetupWorld = {
    options,
    out: [],
    confirms: [],
    prompts: [],
    interactive: [],
    runs: [],
    jobCalls: [],
    installed: new Set<string>(),
    fetchUrls: [],
    replies: {},
    answers: { confirm: [], secrets: [] },
    clock: { now: Date.parse('2026-12-01T00:00:00.000Z') },
    onSleep: null,
    binDir,
    stateRoot,
  };

  return world;
}

/** The secret names the world's state root holds, so a case proves a stored value was not asked for again. */
function storedNames(world: SetupWorld): string[] {
  const index = readSecretsIndex(identityStatePaths(world.stateRoot, world.options.identity).secrets);
  return index.ok ? Object.keys(index.value.entries).sort() : [];
}

afterEach(cleanupTemp);

describe('CS-02 resume a stopped setup asks for no stored secret and starts at the probe', () => {
  it('asks for the token once and resumes at the probe', async () => {
    const world = setupWorld('telegram');
    world.answers.secrets = ['123:planted-token'];
    world.replies = {
      '/deleteWebhook': fixture('telegram-unauthorized'),
      '/getMe': fixture('telegram-unauthorized'),
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'failed', step: 'probe' });
    expect(world.prompts).toEqual(['telegram']);
    expect(storedNames(world)).toEqual(['telegram']);

    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };
    world.fetchUrls.length = 0;
    world.answers.confirm = [];

    const second = await setupChannel(world.options);

    expect(second).toMatchObject({ kind: 'waiting', step: 'roster' });
    expect(world.prompts).toEqual(['telegram']);
    expect(world.fetchUrls.some((url) => url.endsWith('/getMe'))).toBe(true);
    expect(world.confirms.at(-1)).toEqual(['bots channel roster add alice --role owner']);
  });
});

describe('CS-03 host tools install only after a typed yes', () => {
  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  it('runs no brew for any answer but yes', async () => {
    const world = setupWorld('signal');
    writeFakeTool(world, 'brew');
    world.answers.confirm = [false];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'tool:signal-cli' });
    expect(world.runs).toEqual([]);
    expect(world.confirms).toEqual([['brew install signal-cli']]);
  });

  it('runs exactly brew install signal-cli after yes and records the undo', async () => {
    const world = setupWorld('signal');
    writeFakeTool(world, 'brew');
    world.answers.confirm = [true];
    world.answers.secrets = [];
    // A real install leaves the tool on PATH, so the fake run puts one there for the step that follows.
    world.options.host.run = (argv) => {
      world.runs.push(argv);
      writeFakeTool(world, 'signal-cli');
      return { status: 0, stdout: '', stderr: '' };
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'secret:signal' });
    expect(world.runs).toEqual([[join(world.binDir, 'brew'), 'install', 'signal-cli']]);
    expect(world.interactive[0]).toEqual([join(world.binDir, 'signal-cli'), 'link', '-n', 'skilled-bots']);

    const setup = readSetupRecord(world.stateRoot, world.options.identity);
    expect(setup.ok).toBe(true);
    if (!setup.ok) return;
    const entry = setup.value.scopes[channelScope('signal')]?.steps['tool:signal-cli'];
    expect(entry?.by).toBe('setup');
    expect(entry?.undo).toEqual({ kind: 'brew', tool: 'signal-cli' });
  });

  it('prints the formula page and stops manual with no brew', async () => {
    const world = setupWorld('signal');

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'tool:signal-cli' });
    expect(world.out).toContain(
      'install signal-cli from https://formulae.brew.sh/formula/signal-cli, then run this again',
    );
    expect(world.confirms).toEqual([]);
  });
});

describe('CS-04 the shipped Slack manifest and step sheets', () => {
  it('turns on Socket Mode, the Messages tab and interactivity and subscribes message.im', () => {
    const manifest = slackManifest();
    expect(manifest.settings?.socket_mode_enabled).toBe(true);
    expect(manifest.settings?.interactivity?.is_enabled).toBe(true);
    expect(manifest.features?.app_home?.messages_tab_enabled).toBe(true);
    expect(manifest.settings?.event_subscriptions?.bot_events ?? []).toContain('message.im');

    const scopes = botScopes();
    expect(scopes).toContain('chat:write');
    expect(scopes).toContain('im:history');
  });

  it('grants a bot scope for every Slack method the transport calls', () => {
    const source = readFileSync(SLACK_SOURCE, 'utf8');
    const methods = [...new Set([...source.matchAll(CALL_SITE)].map((match) => match[1]))];
    expect(methods.length).toBeGreaterThan(0);
    expect(methods).toContain('chat.postMessage');

    const scopes = botScopes();
    for (const method of methods) {
      expect(Object.keys(METHOD_SCOPES), method).toContain(method);
      for (const scope of METHOD_SCOPES[method]) expect(scopes, `${method} needs ${scope}`).toContain(scope);
    }
  });

  it('ships a step sheet per channel whose manual steps setup prints', () => {
    for (const channel of ['telegram', 'slack', 'signal', 'whatsapp']) {
      const text = readFileSync(resolve(ASSETS, `${channel}.md`), 'utf8');
      expect(text, channel).toContain('## Manual steps');
      expect(text, channel).not.toContain('0.0.0.0');

      const heading = text.indexOf('## Manual steps');
      expect(text.indexOf('\n1. ', heading), channel).toBeGreaterThan(heading);
    }
  });

  it('prints the Slack sheet and the create link before the first prompt', async () => {
    const world = setupWorld('slack');
    // No answer for the first token, so the run stops at that prompt and every
    // line above it is the guidance setup prints before it changes anything.
    world.answers.secrets = [];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'secret:slack' });
    expect(world.prompts).toEqual(['slack']);

    const sheet = manualSteps('slack');
    expect(sheet.length).toBeGreaterThan(0);
    expect(world.out.slice(0, sheet.length)).toEqual(sheet);

    const link = world.out.at(sheet.length) ?? '';
    expect(link.startsWith(CREATE_LINK), link).toBe(true);
    expect(decodeURIComponent(link.slice(CREATE_LINK.length))).toBe(readFileSync(MANIFEST, 'utf8'));
  });
});

describe('CS-05 secrets walked through the vault', () => {
  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  it('stores the Slack tokens from the prompt under the transport names', async () => {
    const world = setupWorld('slack');
    world.answers.secrets = ['xapp-planted', 'xoxb-planted'];
    world.replies = {
      'auth.test': fixture('slack-auth-test'),
      'apps.connections.open': fixture('slack-connections-open'),
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'roster' });
    expect(world.prompts).toEqual(['slack', 'slack-bot']);
    expect(storedNames(world)).toEqual(['slack', 'slack-bot']);
    expect(resolveSecret(world.stateRoot, world.options.identity, 'slack-bot')).toEqual({
      ok: true,
      value: 'xoxb-planted',
    });
  });

  it('asks for no name the index already holds', async () => {
    const world = setupWorld('telegram');
    const held = setSecret({
      stateRoot: world.stateRoot,
      identity: 'acme/widgets',
      name: 'telegram',
      value: '123:held',
      store: 'file',
      setBy: null,
    });
    expect(held.ok).toBe(true);
    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'roster' });
    expect(world.prompts).toEqual([]);
  });

  it('names the rerun that supplies the operator name when none resolved', async () => {
    const world = setupWorld('telegram', { actor: null });
    world.answers.secrets = ['123:held'];
    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({
      kind: 'failed',
      step: 'roster',
      detail: 'no operator name resolved; rerun bots channel setup telegram --as <name>',
    });
  });

  it('generates the WhatsApp verify token, stores it and shows it once', async () => {
    const verifyToken = 'ab'.repeat(32);
    const world = setupWorld('whatsapp', { tunnel: 'quick' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'roster' });
    expect(world.prompts).toEqual(['whatsapp', 'whatsapp-app-secret', 'whatsapp-phone-number-id']);
    expect(storedNames(world)).toEqual([
      'whatsapp',
      'whatsapp-app-secret',
      'whatsapp-phone-number-id',
      'whatsapp-verify-token',
    ]);
    expect(resolveSecret(world.stateRoot, world.options.identity, 'whatsapp-verify-token')).toEqual({
      ok: true,
      value: verifyToken,
    });
    expect(world.out.filter((line) => line.includes(verifyToken))).toHaveLength(1);
  });

  it('stops when signal-cli link fails and asks for no number', async () => {
    const world = setupWorld('signal');
    writeFakeTool(world, 'signal-cli');
    // The link is what makes the number usable, so a link that exited non-zero leaves nothing worth asking for.
    world.options.io.runInteractive = (argv) => {
      world.interactive.push(argv);
      return 1;
    };
    world.answers.secrets = ['+15550000000'];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'secret:signal' });
    expect(world.interactive).toEqual([[join(world.binDir, 'signal-cli'), 'link', '-n', 'skilled-bots']]);
    expect(world.prompts).toEqual([]);
    expect(storedNames(world)).toEqual([]);
  });
});

describe('CS-06 the probe names the exact failure', () => {
  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  it('names the Telegram secret to replace when the token is rejected', async () => {
    const world = setupWorld('telegram');
    world.answers.secrets = ['123:planted'];
    world.replies = {
      '/deleteWebhook': fixture('telegram-unauthorized'),
      '/getMe': fixture('telegram-unauthorized'),
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'probe' });
    const named = world.out.filter((line) => line.startsWith('bots: telegram'));
    expect(named).toEqual([
      'bots: telegram rejected the token in secret telegram: set a new one with bots secret set telegram',
    ]);
  });

  it('names both Slack secrets when a token is rejected', async () => {
    const world = setupWorld('slack');
    world.answers.secrets = ['xapp-p', 'xoxb-p'];
    world.replies = { 'auth.test': fixture('slack-invalid-auth') };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'probe' });
    expect(world.out).toContain('bots: slack rejected a token: check secrets slack (xapp-) and slack-bot (xoxb-)');
  });

  it('names the daemon address when the Signal daemon is unreachable', async () => {
    const world = setupWorld('signal');
    writeFakeTool(world, 'signal-cli');
    world.answers.secrets = ['+15550000000'];
    world.answers.confirm = [true];
    world.replies = { '/api/v1/check': 'throw' };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'probe' });
    const unreachable = world.out.filter((line) => line.includes('signal daemon unreachable'));
    expect(unreachable).toEqual([
      'bots: signal daemon unreachable at http://127.0.0.1:8080: start it with bots enable daemon:signal',
    ]);
    expect(world.out.some((line) => line.includes('+15550000000'))).toBe(false);
  });
});

describe('CS-07 the link code and the wait', () => {
  /** The line the link step prints its code on, so a case takes the code the operator would have read. */
  const CODE_LINE = 'bots: send this code to the bot within five minutes: ';

  it('prints the code and the bot link, and ends linked when the chat sends the code', async () => {
    const world = setupWorld('telegram');
    world.answers.secrets = ['123:planted'];
    world.answers.confirm = [true, true];
    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };

    let polls = 0;
    world.onSleep = () => {
      polls += 1;
      if (polls !== 2) return;
      const printed = world.out.find((line) => line.startsWith(CODE_LINE)) ?? '';
      const paired = pairChat({
        stateRoot: world.stateRoot,
        identity: 'acme/widgets',
        channel: 'telegram',
        chatId: '42',
        senderId: '42',
        text: printed.slice(CODE_LINE.length),
        now: new Date(world.clock.now),
      });
      expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toEqual({ kind: 'done' });
    expect(outcomeExit(outcome)).toBe(0);
    expect(world.out.some((line) => line.startsWith(CODE_LINE))).toBe(true);
    expect(world.out).toContain('bots: open https://t.me/acme_bot');

    const links = readLinks(world.stateRoot, world.options.identity);
    expect(links.ok).toBe(true);
    if (!links.ok) return;
    expect(Object.values(links.value.links).map((record) => record.channel)).toEqual(['telegram']);

    const setup = readSetupRecord(world.stateRoot, world.options.identity);
    expect(setup.ok).toBe(true);
    if (!setup.ok) return;
    const entry = setup.value.scopes[channelScope('telegram')]?.steps.link;
    expect(entry?.by).toBe('setup');
    expect(entry?.undo).toEqual({ kind: 'link', channel: 'telegram' });
  });

  it('stops waiting when the code expires', async () => {
    const world = setupWorld('telegram');
    world.answers.secrets = ['123:planted'];
    world.answers.confirm = [true, true];
    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };
    const started = world.clock.now;

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(outcomeExit(outcome)).toBe(SETUP_EXIT.waiting);
    expect(world.out).toContain('bots: the code expired, run this again for a new one');
    expect(world.clock.now - started).toBeGreaterThanOrEqual(LINK_CODE_TTL_MS);
  });
});

describe('CS-07 the handshake and the callback URL', () => {
  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  it('runs the handshake even when the listener is already up, and prints the callback URL', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // launchd takes the lease as soon as the listener job is enabled, so the listener reads up before the handshake is checked.
    const jobs = world.options.jobs;
    world.options.jobs = {
      installed: jobs.installed,
      install: jobs.install,
      uninstall: jobs.uninstall,
      enable: (id) => {
        const enabled = jobs.enable(id);
        if (id === 'listen:whatsapp') {
          expect(acquireListenLease(world.stateRoot, 'acme/widgets', 'whatsapp').ok).toBe(true);
        }
        return enabled;
      },
    };

    // The listener answers the challenge on loopback and the tunnel carries it on the public host.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(world.fetchUrls).toContain('http://127.0.0.1:8787/');
    expect(world.fetchUrls).toContain('https://bots.example.com/');
    expect(world.out).toContain('bots: whatsapp callback URL: https://bots.example.com/');

    const setup = readSetupRecord(world.stateRoot, world.options.identity);
    expect(setup.ok).toBe(true);
    if (!setup.ok) return;
    expect(setup.value.scopes[channelScope('whatsapp')]?.steps.handshake?.by).toBe('setup');
  });

  it('stops an own tunnel with no hostname and asks for one', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'own' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'job:tunnel:whatsapp' });
    expect(world.out).toContain(
      'bots: an own tunnel needs --hostname <host>, the public host that forwards to http://127.0.0.1:8787; run this again with --hostname <host>',
    );
    expect(world.fetchUrls.filter((url) => url.startsWith('http://127.0.0.1:8787'))).toEqual([]);
  });

  it('names the ingress rule a named tunnel needs', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true];

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'job:tunnel:whatsapp' });
    const ingress = world.out.filter((line) =>
      line.includes('add an ingress rule that sends <host> to http://127.0.0.1:8787 in ~/.cloudflared/config.yml'),
    );
    expect(ingress).toHaveLength(1);
  });

  it('sends the handshake to loopback and then through the named tunnel', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // The listener answers the challenge on loopback and the tunnel carries the same request on the public host.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });
    // A passing public request proves the address the provider will call reaches the listener, so it follows the local one.
    const local = world.fetchUrls.indexOf('http://127.0.0.1:8787/');
    expect(world.fetchUrls.indexOf('https://bots.example.com/')).toBeGreaterThan(local);
    expect(local).toBeGreaterThanOrEqual(0);
    expect(world.out).toContain('bots: whatsapp callback URL: https://bots.example.com/');

    const setup = readSetupRecord(world.stateRoot, world.options.identity);
    expect(setup.ok).toBe(true);
    if (!setup.ok) return;
    expect(setup.value.scopes[channelScope('whatsapp')]?.steps.handshake?.state).toBe('done');
  });

  it('fails the handshake when the body is not the challenge', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // A reply that is not the challenge the run sent proves nothing about the token the listener holds.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response('nope', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'handshake' });
    expect(world.out.some((line) => line.startsWith('bots: whatsapp handshake failed at http://127.0.0.1:8787/'))).toBe(
      true,
    );
  });

  it('names a 200 that answers something other than the challenge as a mismatch, not as a status', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // A 200 only says something answered on the port. The step asks whether the listener echoes the
    // challenge back, so a body that is not it has to be named as that, never as a passing status.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response('nope', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'handshake' });
    const failed = world.out.filter((line) =>
      line.startsWith('bots: whatsapp handshake failed at http://127.0.0.1:8787/'),
    );
    expect(failed.length).toBeGreaterThan(0);
    for (const line of failed) {
      expect(line).toContain('did not echo the challenge');
      expect(line).not.toContain('HTTP 200');
    }
  });

  it('reads an own tunnel back on a flagless check', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'own', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true];

    // launchd takes the lease as soon as the listener job is enabled, so the listener reads up before the handshake is checked.
    const jobs = world.options.jobs;
    world.options.jobs = {
      installed: jobs.installed,
      install: jobs.install,
      uninstall: jobs.uninstall,
      enable: (id) => {
        const enabled = jobs.enable(id);
        if (id === 'listen:whatsapp') {
          expect(acquireListenLease(world.stateRoot, 'acme/widgets', 'whatsapp').ok).toBe(true);
        }
        return enabled;
      },
    };

    // The listener answers the challenge on loopback and the operator's own tunnel carries it on the public host.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'link' });

    // A check names no tunnel flag, so the kind and the host come back from the record the run wrote.
    const checked = await checkChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'job:tunnel:whatsapp')).toMatchObject({
      state: 'skipped',
      detail: 'own tunnel at bots.example.com',
    });
  });

  it('reruns a named tunnel through the public host with no flags', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // The listener answers on loopback while the tunnel is not up yet, so the first run stops at the handshake.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      if (url.startsWith('https://bots.example.com')) return new Response('bad gateway', { status: 502 });
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'failed', step: 'handshake' });

    // The rerun names no flag, so the kind and the host come back from the record the first run wrote.
    world.fetchUrls.length = 0;
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const second = await setupChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(second).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(world.fetchUrls).toEqual(['http://127.0.0.1:8787/', 'https://bots.example.com/']);
    expect(world.out).toContain('bots: whatsapp callback URL: https://bots.example.com/');
  });

  it('keeps the named host through two flagless reruns', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // The listener answers on loopback while the tunnel is not up yet, so the first run stops at the handshake.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      if (url.startsWith('https://bots.example.com')) return new Response('bad gateway', { status: 502 });
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'failed', step: 'handshake' });

    // The first flagless rerun reads the host back from the record, so it must leave that host in the record for the next one.
    const second = await setupChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(second).toMatchObject({ kind: 'failed', step: 'handshake' });

    // The third run names no flag either, so a host the second run erased would send the handshake to loopback alone.
    world.fetchUrls.length = 0;
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const third = await setupChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(third).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(world.fetchUrls).toEqual(['http://127.0.0.1:8787/', 'https://bots.example.com/']);
    expect(world.out).toContain('bots: whatsapp callback URL: https://bots.example.com/');
  });

  it('uses a host changed on a rerun in the next flagless run', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // The listener answers on loopback while the tunnel is not up yet, so the first run stops at the handshake.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      if (url.startsWith('https://bots.example.com')) return new Response('bad gateway', { status: 502 });
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'failed', step: 'handshake' });

    // A rerun that names a new host keeps the installed job, so the check is what carries the new host into the record.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://b.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      if (url.startsWith('https://b.example.com')) return new Response('bad gateway', { status: 502 });
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const second = await setupChannel({ ...world.options, tunnel: 'named', hostname: 'b.example.com' });

    expect(second).toMatchObject({ kind: 'failed', step: 'handshake' });

    // A check names no flag, so the host it reports is the one the record holds.
    const checked = await checkChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'job:tunnel:whatsapp')).toMatchObject({
      state: 'done',
      detail: 'named tunnel at b.example.com',
    });

    // The next flagless run walks the host the record holds and never the one the first run named.
    world.fetchUrls.length = 0;
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://b.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const third = await setupChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(third).toMatchObject({ kind: 'waiting', step: 'link' });
    expect(world.fetchUrls).toEqual(['http://127.0.0.1:8787/', 'https://b.example.com/']);
    expect(world.out).toContain('bots: whatsapp callback URL: https://b.example.com/');
  });
});

describe('CS-07 the tunnel plan names commands that work', () => {
  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  it('plans the setup run that installs a quick tunnel, not a schedule verb that refuses', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'quick' });
    writeFakeTool(world, 'cloudflared');

    const plan = await planChannel(world.options);

    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.value).toContain('bots channel setup whatsapp --tunnel quick');
    expect(plan.value.filter((line) => line.startsWith('bots schedule install tunnel:whatsapp'))).toEqual([]);
  });

  it('plans the named tunnel rerun with the host it answers on', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');

    const plan = await planChannel(world.options);

    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.value).toContain('bots channel setup whatsapp --tunnel named --hostname bots.example.com');

    // A run that named no host still gets a command the operator can paste, with the placeholder left to fill.
    const pending = await planChannel({ ...world.options, hostname: undefined });
    expect(pending.ok).toBe(true);
    if (!pending.ok) return;
    expect(pending.value).toContain('bots channel setup whatsapp --tunnel named --hostname <host>');
  });

  it('plans no tunnel command for an own tunnel', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'own', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');

    const settled = await planChannel(world.options);

    expect(settled.ok).toBe(true);
    if (!settled.ok) return;
    expect(settled.value.filter((line) => line.includes('tunnel:whatsapp') || line.includes('--tunnel'))).toEqual([]);

    // An own tunnel with no host stops at the step, so the plan gathers its commands and still names none.
    const pending = await planChannel({ ...world.options, hostname: undefined });
    expect(pending.ok).toBe(true);
    if (!pending.ok) return;
    expect(pending.value.filter((line) => line.includes('tunnel:whatsapp') || line.includes('--tunnel'))).toEqual([]);
  });

  it('leaves the cloudflared tool step out of an own tunnel walk', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'own', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');

    const checked = await checkChannel(world.options);

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    // An own tunnel runs no cloudflared command, so its walk holds no tool step to find or install.
    expect(checked.value.rows.find((row) => row.id === 'tool:cloudflared')).toBeUndefined();

    const namedWorld = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(namedWorld, 'cloudflared');

    const named = await checkChannel(namedWorld.options);

    expect(named.ok).toBe(true);
    if (!named.ok) return;
    expect(named.value.rows.find((row) => row.id === 'tool:cloudflared')).toBeDefined();
  });

  it('plans the two schedule verbs once the install record exists', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    const label = buildTunnelLabel(world.options.identity, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    const record = installFile(world.stateRoot, world.options.identity, 'tunnel.whatsapp');
    mkdirSync(dirname(record), { recursive: true });
    // A record that landed held disabled is the state where the job is not installed yet and the record already exists.
    writeFileSync(record, JSON.stringify({ schemaVersion: 1, labels: [label.value], hold: 'first-install' }));

    const plan = await planChannel(world.options);

    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.value).toContain('bots schedule install tunnel:whatsapp');
    expect(plan.value).toContain('bots enable tunnel:whatsapp');
  });

  it('reads a quick tunnel from its install record when the step detail names none', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'quick' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // A quick tunnel answers on loopback alone, so the handshake passes and the run stops at the link.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787')) throw new TypeError(`unexpected fetch: ${url}`);
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'waiting', step: 'link' });

    // The job's own record is what a run that wrote no kind into the detail still leaves behind.
    const label = buildTunnelLabel(world.options.identity, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    const install = installFile(world.stateRoot, world.options.identity, 'tunnel.whatsapp');
    mkdirSync(dirname(install), { recursive: true });
    writeFileSync(
      install,
      JSON.stringify({ schemaVersion: 1, labels: [label.value], tunnel: { kind: 'quick' }, hold: null }),
    );

    // A detail that names no kind is what a record written before the detail carried one holds.
    const recordPath = setupFile(world.stateRoot, world.options.identity);
    const record = JSON.parse(readFileSync(recordPath, 'utf8')) as {
      scopes: Record<string, { steps: Record<string, { detail: string | null }> }>;
    };
    const tunnel = record.scopes[channelScope('whatsapp')]?.steps['job:tunnel:whatsapp'];
    if (tunnel === undefined) throw new Error('the run recorded no tunnel step');
    tunnel.detail = null;
    writeFileSync(recordPath, JSON.stringify(record));

    const checked = await checkChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    expect(checked.value.rows.find((row) => row.id === 'job:tunnel:whatsapp')).toMatchObject({
      state: 'done',
      detail: 'quick tunnel',
    });

    // A flagless plan walks the quick tunnel the install record names, never the named default.
    const plan = await planChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(plan.ok).toBe(true);
    if (!plan.ok) return;
    expect(plan.value.filter((line) => line.includes('--tunnel named'))).toEqual([]);
  });

  it('keeps the installed quick kind when a rerun names another', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'quick' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // A quick tunnel answers on loopback alone, so the handshake passes and the run stops at the link.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787')) throw new TypeError(`unexpected fetch: ${url}`);
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const first = await setupChannel(world.options);

    expect(first).toMatchObject({ kind: 'waiting', step: 'link' });

    // The job's own record is what a run that wrote no kind into the detail still leaves behind.
    const label = buildTunnelLabel(world.options.identity, 'whatsapp');
    if (!label.ok) throw new Error(label.reason);
    const install = installFile(world.stateRoot, world.options.identity, 'tunnel.whatsapp');
    mkdirSync(dirname(install), { recursive: true });
    writeFileSync(
      install,
      JSON.stringify({ schemaVersion: 1, labels: [label.value], tunnel: { kind: 'quick' }, hold: null }),
    );

    // A rerun that names another kind never reinstalls the job, so the installed record is the kind it keeps.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://h.example.com/')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    // The rerun's own outcome is not the point, only that it settles without throwing.
    await setupChannel({ ...world.options, tunnel: 'named', hostname: 'h.example.com' });

    const checked = await checkChannel({ ...world.options, tunnel: undefined, hostname: undefined });

    expect(checked.ok).toBe(true);
    if (!checked.ok) return;
    const row = checked.value.rows.find((entry) => entry.id === 'job:tunnel:whatsapp');
    expect(row?.state).toBe('done');
    expect(row?.detail).toMatch(/^quick tunnel/);
  });
});

describe('CS-11 no secret outside the vault', () => {
  /** The line the link step prints its code on, so the case takes the code the operator would have read. */
  const CODE_LINE = 'bots: send this code to the bot within five minutes: ';

  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  /**
   * Three channels walked on one state root while the global fetch throws, so a
   * value that left the vault would land in a file, a command line or a printed
   * line rather than in a network call.
   */
  it('keeps every planted value inside secrets/ while the global fetch throws', async () => {
    const telegramToken = 'planted-telegram-9d1';
    const whatsappValues = ['planted-wa-access-4c2', 'planted-wa-app-7e5', 'planted-wa-phone-1b8'];
    const signalNumber = '+15557770000';
    const planted = [telegramToken, ...whatsappValues, signalNumber];
    const verifyToken = 'ab'.repeat(32);
    const stateRoot = tempDir('bots-setup-');

    vi.stubGlobal('fetch', () => {
      throw new Error('global fetch must not be called');
    });
    try {
      const telegram = setupWorld('telegram', {}, stateRoot);
      telegram.answers.secrets = [telegramToken];
      telegram.answers.confirm = [true, true];
      telegram.replies = {
        '/deleteWebhook': fixture('telegram-delete-webhook'),
        '/getMe': fixture('telegram-get-me'),
      };

      let polls = 0;
      telegram.onSleep = () => {
        polls += 1;
        if (polls !== 2) return;
        const printed = telegram.out.find((line) => line.startsWith(CODE_LINE)) ?? '';
        const paired = pairChat({
          stateRoot,
          identity: 'acme/widgets',
          channel: 'telegram',
          chatId: '42',
          senderId: '42',
          text: printed.slice(CODE_LINE.length),
          now: new Date(telegram.clock.now),
        });
        expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });
      };

      expect(await setupChannel(telegram.options)).toEqual({ kind: 'done' });

      const whatsapp = setupWorld('whatsapp', { tunnel: 'quick' }, stateRoot);
      writeFakeTool(whatsapp, 'cloudflared');
      whatsapp.answers.secrets = [...whatsappValues];

      // One identity's roster serves every channel, so the telegram run already added the owner and this run stops at the listener job's confirm.
      expect(await setupChannel(whatsapp.options)).toMatchObject({ kind: 'waiting', step: 'job:listen:whatsapp' });

      const signal = setupWorld('signal', {}, stateRoot);
      writeFakeTool(signal, 'signal-cli');
      signal.answers.secrets = [signalNumber];

      expect(await setupChannel(signal.options)).toMatchObject({ kind: 'waiting', step: 'job:daemon:signal' });

      // One channel's setup never switches off another, so the config the listener reads keeps every channel it saw.
      const config = readChannelConfig(stateRoot, 'acme/widgets');
      expect(config.ok).toBe(true);
      if (!config.ok) return;
      expect(Object.keys(config.value.channels).sort()).toEqual(['signal', 'telegram', 'whatsapp']);

      for (const world of [telegram, whatsapp, signal]) {
        for (const value of planted) {
          expect(world.out.filter((line) => line.includes(value))).toEqual([]);
          expect(world.runs.filter((argv) => argv.some((arg) => arg.includes(value)))).toEqual([]);
          expect(world.interactive.filter((argv) => argv.some((arg) => arg.includes(value)))).toEqual([]);
          expect(world.jobCalls.filter((entry) => entry.includes(value))).toEqual([]);
        }
      }

      // Meta's panel needs the token before the store stops showing it, so the one line that hands it over is the only output holding a stored value.
      expect(whatsapp.out.filter((line) => line.includes(verifyToken))).toHaveLength(1);
      for (const world of [telegram, signal]) {
        expect(world.out.some((line) => line.includes(verifyToken))).toBe(false);
      }

      // The vault folder is the one place a value is kept, so it is the one folder this sweep leaves out.
      const files = filesUnder(stateRoot).filter((path) => !path.includes('/secrets/'));
      expect(files.length).toBeGreaterThan(0);
      for (const path of files) {
        const text = readFileSync(path, 'utf8');
        for (const value of planted) expect(text, path).not.toContain(value);
        expect(text, path).not.toContain(verifyToken);
      }
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('keeps the verify token out of a handshake error', async () => {
    const verifyToken = 'ab'.repeat(32);
    const world = setupWorld('whatsapp', { tunnel: 'own', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true];
    // A fetch that refuses an address describes the whole URL it was given, which is where the verify token travels.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787')) throw new TypeError(`Failed to parse URL from ${url}`);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'handshake' });
    expect(world.out.filter((line) => line.includes(verifyToken))).toHaveLength(1);
    expect(readFileSync(setupFile(world.stateRoot, world.options.identity), 'utf8')).not.toContain(verifyToken);
  });

  it('refuses a malformed hostname before any step runs', async () => {
    const world = setupWorld('whatsapp', { hostname: 'bad host' });

    const outcome = await setupChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'failed', step: 'hostname' });
    expect(world.prompts).toEqual([]);
    expect(world.confirms).toEqual([]);
    expect(existsSync(setupFile(world.stateRoot, world.options.identity))).toBe(false);
  });

  it('refuses a malformed hostname in --check and in the plan', async () => {
    const world = setupWorld('whatsapp', { hostname: 'bad host' });

    expect(await checkChannel(world.options)).toMatchObject({ ok: false, reason: 'hostname-invalid' });
    expect(await planChannel(world.options)).toMatchObject({ ok: false, reason: 'hostname-invalid' });
    expect(existsSync(setupFile(world.stateRoot, world.options.identity))).toBe(false);
  });

  it('reads no host with a slash back from the record', async () => {
    const world = setupWorld('whatsapp', { tunnel: 'named', hostname: 'bots.example.com' });
    writeFakeTool(world, 'cloudflared');
    world.answers.secrets = ['wa-access-planted', 'wa-app-secret-planted', 'wa-phone-id-planted'];
    world.answers.confirm = [true, true, true];

    // The listener answers on loopback while the tunnel is not up yet, so the first run stops at the handshake.
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      if (!url.startsWith('http://127.0.0.1:8787') && !url.startsWith('https://bots.example.com')) {
        throw new TypeError(`unexpected fetch: ${url}`);
      }
      world.fetchUrls.push(url.split('?')[0]);
      if (url.startsWith('https://bots.example.com')) return new Response('bad gateway', { status: 502 });
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    expect(await setupChannel(world.options)).toMatchObject({ kind: 'failed', step: 'handshake' });

    // An edited record is the one place a host arrives without a flag, so the detail is rewritten to carry a path.
    const record = setupFile(world.stateRoot, world.options.identity);
    const parsed = JSON.parse(readFileSync(record, 'utf8')) as {
      scopes: Record<string, { steps: Record<string, { detail: string | null }> }>;
    };
    const tunnel = parsed.scopes[channelScope('whatsapp')].steps['job:tunnel:whatsapp'];
    expect(tunnel.detail).toBe('named tunnel at bots.example.com');
    tunnel.detail = 'named tunnel at evil.example/x';
    writeFileSync(record, JSON.stringify(parsed), { mode: statSync(record).mode & 0o777 });

    // The flagless rerun reads the kind back but must refuse the host, so the handshake stays on loopback.
    world.fetchUrls.length = 0;
    world.options.host.fetch = async (input) => {
      const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
      world.fetchUrls.push(url.split('?')[0]);
      return new Response(new URL(url).searchParams.get('hub.challenge') ?? '', { status: 200 });
    };

    expect(await setupChannel({ ...world.options, tunnel: undefined, hostname: undefined })).toMatchObject({
      kind: 'waiting',
      step: 'link',
    });
    expect(world.fetchUrls).toEqual(['http://127.0.0.1:8787/']);
    expect(world.fetchUrls.filter((url) => url.includes('evil.example'))).toEqual([]);
  });
});

describe('CS-10 remove reverses what setup did', () => {
  /** The line the link step prints its code on, so a case takes the code the operator would have read. */
  const CODE_LINE = 'bots: send this code to the bot within five minutes: ';

  /**
   * An executable file named `name` in the world's PATH folder, so the tool
   * lookup finds it there while no test ever runs it.
   */
  function writeFakeTool(world: SetupWorld, name: string): void {
    const path = join(world.binDir, name);
    writeFileSync(path, '#!/bin/sh\nexit 1\n');
    chmodSync(path, 0o755);
  }

  /**
   * A sleep hook that pairs the printed code from one chat on the first poll,
   * so the wait ends at once and the links file holds the link the operator
   * would have made. A later poll leaves the file alone, because the code is
   * spent after one pairing.
   */
  function pairOnFirstPoll(world: SetupWorld, chatId: string): void {
    let polls = 0;
    world.onSleep = () => {
      polls += 1;
      if (polls !== 1) return;
      const printed = world.out.find((line) => line.startsWith(CODE_LINE)) ?? '';
      const paired = pairChat({
        stateRoot: world.stateRoot,
        identity: world.options.identity,
        channel: world.options.channel,
        chatId,
        senderId: chatId,
        text: printed.slice(CODE_LINE.length),
        now: new Date(world.clock.now),
      });
      expect(paired).toMatchObject({ ok: true, value: { kind: 'linked' } });
    };
  }

  /**
   * A telegram run taken all the way to done: the token stored, the provider
   * replaying a passing probe and one yes each for the roster owner and the
   * listener job. Removal is only meaningful over a record setup completed, so
   * every case here starts from this run.
   */
  async function fullTelegramSetup(world: SetupWorld): Promise<void> {
    world.answers.secrets = ['123:planted'];
    world.answers.confirm = [true, true];
    world.replies = {
      '/deleteWebhook': fixture('telegram-delete-webhook'),
      '/getMe': fixture('telegram-get-me'),
    };
    pairOnFirstPoll(world, '42');

    expect(await setupChannel(world.options)).toEqual({ kind: 'done' });
  }

  it('uninstalls the job, unlinks, forgets what setup stored and keeps a secret that was there before', async () => {
    const world = setupWorld('telegram');
    const held = setSecret({
      stateRoot: world.stateRoot,
      identity: world.options.identity,
      name: 'other',
      value: 'kept',
      store: 'file',
      setBy: null,
    });
    expect(held.ok).toBe(true);
    await fullTelegramSetup(world);
    world.confirms.length = 0;
    world.answers.confirm = [true];

    const outcome = await removeChannel(world.options);

    expect(outcome).toEqual({ kind: 'done' });
    expect(world.jobCalls).toContain('uninstall:listen:telegram');

    const links = readLinks(world.stateRoot, world.options.identity);
    expect(links.ok).toBe(true);
    if (!links.ok) return;
    expect(Object.values(links.value.links).map((record) => record.channel)).toEqual([]);

    expect(storedNames(world)).toEqual(['other']);

    const setup = readSetupRecord(world.stateRoot, world.options.identity);
    expect(setup.ok).toBe(true);
    if (!setup.ok) return;
    expect(setup.value.scopes[channelScope('telegram')]).toBeUndefined();

    expect(world.confirms).toHaveLength(1);
    expect(world.confirms[0]).toEqual([
      'bots channel unlink telegram',
      'bots schedule uninstall listen:telegram',
      'bots secret forget telegram',
    ]);
    expect(world.out).toContain('bots: delete the bot with /deletebot in BotFather if you no longer need it');
  });

  it('changes nothing on any answer but yes', async () => {
    const world = setupWorld('telegram');
    await fullTelegramSetup(world);
    world.answers.confirm = [false];
    const record = setupFile(world.stateRoot, world.options.identity);
    const before = readFileSync(record);

    const outcome = await removeChannel(world.options);

    expect(outcome).toMatchObject({ kind: 'waiting', step: 'remove' });
    expect(world.jobCalls.filter((call) => call.startsWith('uninstall:'))).toEqual([]);
    expect(storedNames(world)).toContain('telegram');

    const links = readLinks(world.stateRoot, world.options.identity);
    expect(links.ok).toBe(true);
    if (!links.ok) return;
    expect(Object.values(links.value.links).map((record) => record.channel)).toEqual(['telegram']);
    expect(readFileSync(record).equals(before)).toBe(true);
  });

  it('asks its own yes before uninstalling a brew tool setup installed, and never removes one it found', async () => {
    const installed = setupWorld('signal');
    writeFakeTool(installed, 'brew');
    // A real install leaves the tool on PATH, so the fake run puts one there for the step that follows.
    installed.options.host.run = (argv) => {
      installed.runs.push(argv);
      writeFakeTool(installed, 'signal-cli');
      return { status: 0, stdout: '', stderr: '' };
    };
    installed.answers.confirm = [true];
    installed.answers.secrets = [];

    expect(await setupChannel(installed.options)).toMatchObject({ kind: 'waiting', step: 'secret:signal' });

    installed.answers.secrets = ['+15550000000'];
    installed.answers.confirm = [true, true, true];
    installed.replies = { '/api/v1/check': { status: 200, body: {} } };
    pairOnFirstPoll(installed, '+15551110000');

    expect(await setupChannel(installed.options)).toEqual({ kind: 'done' });

    const asked = installed.confirms.length;
    installed.answers.confirm = [true, false];

    expect(await removeChannel(installed.options)).toEqual({ kind: 'done' });
    expect(installed.confirms.slice(asked)).toHaveLength(2);
    expect(installed.confirms.at(-1)).toEqual(['brew uninstall signal-cli']);
    expect(installed.runs.filter((argv) => argv.some((arg) => arg.includes('uninstall')))).toEqual([]);
    expect(installed.out).toContain('bots: remove the linked device skilled-bots in Signal under Settings, Linked devices');

    // A tool the operator already had is recorded as found, so removal never offers to uninstall it.
    const found = setupWorld('signal');
    writeFakeTool(found, 'signal-cli');
    found.answers.secrets = ['+15550000000'];
    found.answers.confirm = [true, true, true];
    found.replies = { '/api/v1/check': { status: 200, body: {} } };
    pairOnFirstPoll(found, '+15551110000');

    expect(await setupChannel(found.options)).toEqual({ kind: 'done' });

    const foundAsked = found.confirms.length;
    found.answers.confirm = [true];

    expect(await removeChannel(found.options)).toEqual({ kind: 'done' });
    const removal = found.confirms.slice(foundAsked);
    expect(removal).toHaveLength(1);
    expect(removal[0].some((command) => command.includes('brew'))).toBe(false);
    expect(found.runs.filter((argv) => argv.some((arg) => arg.includes('uninstall')))).toEqual([]);
  });

  it('runs brew uninstall signal-cli after its own yes', async () => {
    const world = setupWorld('signal');
    writeFakeTool(world, 'brew');
    // A real install leaves the tool on PATH, so the fake run puts one there for the step that follows.
    world.options.host.run = (argv) => {
      world.runs.push(argv);
      writeFakeTool(world, 'signal-cli');
      return { status: 0, stdout: '', stderr: '' };
    };
    world.answers.confirm = [true];
    world.answers.secrets = [];

    expect(await setupChannel(world.options)).toMatchObject({ kind: 'waiting', step: 'secret:signal' });

    world.answers.secrets = ['+15550000000'];
    world.answers.confirm = [true, true, true];
    world.replies = { '/api/v1/check': { status: 200, body: {} } };
    pairOnFirstPoll(world, '+15551110000');

    expect(await setupChannel(world.options)).toEqual({ kind: 'done' });

    world.answers.confirm = [true, true];

    expect(await removeChannel(world.options)).toEqual({ kind: 'done' });
    expect(world.runs.at(-1)).toEqual([join(world.binDir, 'brew'), 'uninstall', 'signal-cli']);
  });
});
