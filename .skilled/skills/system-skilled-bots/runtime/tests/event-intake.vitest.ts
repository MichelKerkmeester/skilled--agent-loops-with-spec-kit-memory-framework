// ───────────────────────────────────────────────────────────────────
// MODULE: Event Intake Tests
// ───────────────────────────────────────────────────────────────────
//
// The intake verifies, dedupes and filters provider events in temp worlds,
// signing every body with a test secret so no vault is read and no real one
// is ever needed.

import { spawnSync } from 'node:child_process';
import { createHmac } from 'node:crypto';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { adapterFor } from '../lib/event-adapters.js';
import { DEFAULT_POLL_TOKEN_NAME, defaultSecretName, handleIntakeEvent, INTAKE_HOST, pollIntake, pollStartExpressions, reconcileStatusEntries, startIntake, statusEntryEventId } from '../lib/event-intake.js';
import { installSchedule, LISTEN_THROTTLE_SECONDS, readInstallRecord, uninstallSchedule } from '../lib/installer.js';
import { buildIntakeLabel, parseLabel } from '../lib/label.js';
import { defaultRepoConfig } from '../lib/repo-config.js';
import { enqueueRequest, queueFolders, queuePaths } from '../lib/request-queue.js';
import { buildRequest, eventDigest } from '../lib/request-record.js';
import { setSecret } from '../lib/secrets.js';
import { identityStatePaths, installFile, userStateRoot } from '../lib/state-root.js';
import { setSwitch } from '../lib/switches.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp, isolatedEnv, tempDir, tempRepo, tempSkilledTree, writeConfig } from './support.js';

import type { IntakeProvider } from '../lib/event-adapters.js';
import type { IntakeContext } from '../lib/event-intake.js';
import type { CommandResult, InstallerSeams } from '../lib/installer.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

/** The secret every body in this suite is signed with. */
const SECRET = 'intake-test-secret-5e1d';

/** The clock a signed timestamp is checked against. */
const NOW = new Date('2026-12-01T12:00:00.000Z');

/** The path to the recorded webhook bodies and the event bot. */
const FIXTURES = resolve(import.meta.dirname, 'fixtures', 'event-intake');

/** One recorded fixture, as the bytes its provider would have sent. */
function fixture(name: string): Buffer {
  return readFileSync(join(FIXTURES, name));
}

/** The digest one body is signed with, in the lower-case hex every adapter compares. */
function sign(body: Buffer, secret: string = SECRET): string {
  return createHmac('sha256', secret).update(body).digest('hex');
}

/** A temp world whose checkout holds the one bot that takes a ClickUp event. */
function eventWorld(): BotWorld {
  const world = botWorld();
  writeBot(world, 'review-bot', fixture('review-bot.md').toString('utf8'));
  return world;
}

/** Everything one event is handled with, against a world's own queue and a fixed clock. */
function contextFor(world: BotWorld, provider: IntakeProvider): IntakeContext {
  return {
    adapter: adapterFor(provider),
    checkoutRoot: world.checkoutRoot,
    identity: IDENTITY,
    stateRoot: world.stateRoot,
    secret: SECRET,
    now: () => NOW,
  };
}

/** The requests waiting in a world's inbox, or none when the intake never made the folder. */
function inbox(world: BotWorld): string[] {
  const folder = queuePaths(world.stateRoot, IDENTITY).inbox;
  return existsSync(folder) ? readdirSync(folder) : [];
}

/** A Linear body stamped with one clock reading, so the staleness check has a known input. */
function linearBody(timestamp: number): Buffer {
  const payload = JSON.parse(fixture('linear-issue.json').toString('utf8')) as Record<string, unknown>;
  return Buffer.from(JSON.stringify({ ...payload, webhookTimestamp: timestamp }));
}

// ───────────────────────────────────────────────────────────────────
// INSTALL WORLD
// ───────────────────────────────────────────────────────────────────

// Mirrors the installer suite's fake, so no test here reaches the real scheduler.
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

/** A folder holding `.skilled/bin/bots.cjs` and an installed runtime, as a real tree would. */
function makeRunnerTree(root: string): string {
  mkdirSync(join(root, '.skilled', 'bin'), { recursive: true });
  writeFileSync(join(root, '.skilled', 'bin', 'bots.cjs'), '// stand-in runner\n');
  const tsx = join(root, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'node_modules', 'tsx');
  mkdirSync(tsx, { recursive: true });
  writeFileSync(join(tsx, 'package.json'), '{}');
  return root;
}

/** A job file read back as JSON by the real plutil, run only on a file in a temp folder. */
function plistJson(path: string): Record<string, unknown> {
  const run = spawnSync('/usr/bin/plutil', ['-convert', 'json', '-o', '-', path], { encoding: 'utf8' });
  return JSON.parse(run.stdout) as Record<string, unknown>;
}

/** A temp world whose install reaches a temp agents folder and the in-memory scheduler. */
function intakeInstallWorld() {
  const checkoutRoot = tempRepo();
  writeConfig(checkoutRoot, { identity: IDENTITY });
  makeRunnerTree(checkoutRoot);
  const skilledTree = tempSkilledTree(true);
  const agentsDir = tempDir('bots-agents-');
  const stateHome = tempDir('bots-state-');
  const env = isolatedEnv(stateHome);
  const stateRoot = userStateRoot(defaultRepoConfig(), env);
  const scheduler = new FakeScheduler();
  const seams: Partial<InstallerSeams> = {
    agentsDir,
    accountHome: tempDir('bots-account-'),
    domain: 'gui/501',
    launchctl: scheduler.launchctl,
    plutil: (args) => {
      const run = spawnSync('/usr/bin/plutil', args, { encoding: 'utf8' });
      return { status: run.status, stdout: run.stdout, stderr: run.stderr };
    },
    checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
  };
  return {
    checkoutRoot,
    skilledTree,
    stateRoot,
    env,
    scheduler,
    input: (botId: string) => ({ checkoutRoot, skilledTree, botId, env, seams }),
  };
}

describe('WF-09 clickup signed event enqueues once and dedupes', () => {
  it('enqueues one request for a signed event and answers a resend as a duplicate', () => {
    const w = eventWorld();
    const body = fixture('clickup-task-status.json');
    const headers = { 'x-signature': sign(body) };

    const first = handleIntakeEvent(contextFor(w, 'clickup'), body, headers);
    expect(first.status).toBe(200);
    expect(first.body.ok).toBe(true);
    expect(first.body.event).toBe('taskStatusUpdated');
    expect(first.body.bots).toEqual([{ botId: 'review-bot', outcome: 'enqueued', requestId: expect.any(String) }]);

    const second = handleIntakeEvent(contextFor(w, 'clickup'), body, headers);
    expect(second.status).toBe(200);
    const again = second.body.bots as Array<{ outcome: string }>;
    expect(again[0]?.outcome).toBe('duplicate');

    const waiting = inbox(w);
    expect(waiting).toHaveLength(1);
    const stored = JSON.parse(readFileSync(join(queuePaths(w.stateRoot, IDENTITY).inbox, waiting[0]), 'utf8')) as Record<string, unknown>;
    expect(stored.source).toBe('clickup');
    expect(stored.idempotencyKey).toBe('clickup:7fa3ec74-69a8-4530-a251-8a13730bd204:2800763136717140857');
    expect(stored.prompt).toBe('event: taskStatusUpdated\ntask_id: 1vj37mc');
    expect(stored.workflowId).toBe('review-bot');
  });

  it('refuses a wrong signature and enqueues nothing', () => {
    const w = eventWorld();
    const body = fixture('clickup-task-status.json');

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body, 'wrong-secret') });
    expect(answer.status).toBe(401);
    expect(answer.body).toEqual({ ok: false, reason: 'intake-signature-invalid' });
    expect(inbox(w)).toEqual([]);
  });

  it('refuses a missing or empty signature and enqueues nothing', () => {
    const w = eventWorld();
    const body = fixture('clickup-task-status.json');
    const signatures: Record<string, string>[] = [{}, { 'x-signature': '' }];

    for (const headers of signatures) {
      const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, headers);
      expect(answer.status).toBe(401);
      expect(answer.body).toEqual({ ok: false, reason: 'intake-signature-invalid' });
    }
    expect(inbox(w)).toEqual([]);
  });

  it('answers an event its filter does not take with 200 and enqueues nothing', () => {
    const w = eventWorld();
    const payload = JSON.parse(fixture('clickup-task-status.json').toString('utf8')) as {
      history_items: Array<{ after: { status: string } }>;
    };
    payload.history_items[0].after.status = 'in progress';
    const body = Buffer.from(JSON.stringify(payload));

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.status).toBe(200);
    expect(answer.body.bots).toEqual([]);
    expect(inbox(w)).toEqual([]);
  });

  it('answers a signed event no bot takes with 200 even when it carries no event id', () => {
    const w = eventWorld();
    const body = Buffer.from(JSON.stringify({
      event: 'taskDeleted',
      task_id: '1vj37mc',
      webhook_id: '7fa3ec74-69a8-4530-a251-8a13730bd204',
    }));

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.status).toBe(200);
    expect(answer.body.event).toBe('taskDeleted');
    expect(answer.body.bots).toEqual([]);
    expect(inbox(w)).toEqual([]);
  });

  it('refuses a taken event that carries no event id', () => {
    const w = eventWorld();
    const payload = JSON.parse(fixture('clickup-task-status.json').toString('utf8')) as {
      webhook_id?: string;
    };
    delete payload.webhook_id;
    const body = Buffer.from(JSON.stringify(payload));

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.status).toBe(400);
    expect(answer.body).toEqual({ ok: false, reason: 'intake-event-invalid' });
    expect(inbox(w)).toEqual([]);
  });
});

describe('WF-09 linear signed timestamp is checked', () => {
  it('refuses a correctly signed event stamped ten minutes ago as intake-timestamp-stale', () => {
    const w = eventWorld();
    const body = linearBody(NOW.getTime() - 600_000);

    const answer = handleIntakeEvent(contextFor(w, 'linear'), body, {
      'linear-signature': sign(body),
      'linear-event': 'Issue',
      'linear-delivery': 'dlv-1',
    });
    expect(answer.status).toBe(401);
    expect(answer.body.reason).toBe('intake-timestamp-stale');
    expect(inbox(w)).toEqual([]);
  });

  it('refuses a correctly signed event stamped ten minutes ahead as intake-timestamp-stale', () => {
    const w = eventWorld();
    const body = linearBody(NOW.getTime() + 600_000);

    const answer = handleIntakeEvent(contextFor(w, 'linear'), body, {
      'linear-signature': sign(body),
      'linear-event': 'Issue',
      'linear-delivery': 'dlv-2',
    });
    expect(answer.status).toBe(401);
    expect(answer.body.reason).toBe('intake-timestamp-stale');
    expect(inbox(w)).toEqual([]);
  });

  it('takes a fresh event and answers it as filtered, since no bot starts on linear', () => {
    const w = eventWorld();
    const body = linearBody(NOW.getTime() - 5_000);

    const answer = handleIntakeEvent(contextFor(w, 'linear'), body, {
      'linear-signature': sign(body),
      'linear-event': 'Issue',
      'linear-delivery': 'dlv-1',
    });
    expect(answer.status).toBe(200);
    expect(answer.body.ok).toBe(true);
    expect(answer.body.event).toBe('Issue');
    expect(answer.body.bots).toEqual([]);
  });

  it('reads the event name from the signed body, not the header', () => {
    const w = eventWorld();
    const body = linearBody(NOW.getTime() - 5_000);

    const answer = handleIntakeEvent(contextFor(w, 'linear'), body, {
      'linear-signature': sign(body),
      'linear-event': 'Comment',
      'linear-delivery': 'dlv-3',
    });
    expect(answer.status).toBe(200);
    expect(answer.body.event).toBe('Issue');
  });

  it('refuses an event with no signed timestamp', () => {
    const w = eventWorld();
    const body = Buffer.from(JSON.stringify({ action: 'update' }));

    const answer = handleIntakeEvent(contextFor(w, 'linear'), body, {
      'linear-signature': sign(body),
      'linear-event': 'Issue',
      'linear-delivery': 'dlv-1',
    });
    expect(answer.status).toBe(401);
    expect(answer.body.reason).toBe('intake-timestamp-stale');
  });
});

describe('WF-09 github verifies raw bytes and limits the body', () => {
  it('verifies the signature over the raw bytes as sent', () => {
    const w = eventWorld();
    const body = fixture('github-pull-request.json');
    const headers = {
      'x-hub-signature-256': `sha256=${sign(body)}`,
      'x-github-event': 'pull_request',
      'x-github-delivery': '72d3162e-cc78-11e3-81ab-4c9367dc0958',
    };

    const answer = handleIntakeEvent(contextFor(w, 'github'), body, headers);
    expect(answer.status).toBe(200);
    expect(answer.body.event).toBe('pull_request');

    const compact = Buffer.from(JSON.stringify(JSON.parse(body.toString('utf8'))));
    expect(compact.equals(body)).toBe(false);
    const reformatted = handleIntakeEvent(contextFor(w, 'github'), compact, headers);
    expect(reformatted.status).toBe(401);
    expect(reformatted.body.reason).toBe('intake-signature-invalid');
  });

  it('refuses a body over the row limit with 413 even when it is signed', () => {
    const w = eventWorld();
    const big = Buffer.alloc(adapterFor('github').bodyLimitBytes + 1, 0x20);

    const answer = handleIntakeEvent(contextFor(w, 'github'), big, {
      'x-hub-signature-256': `sha256=${sign(big)}`,
      'x-github-event': 'push',
      'x-github-delivery': 'dlv-big',
    });
    expect(answer.status).toBe(413);
    expect(answer.body.reason).toBe('intake-body-too-large');
  });

  it('refuses a signature without its sha256= prefix', () => {
    const w = eventWorld();
    const body = fixture('github-pull-request.json');

    const answer = handleIntakeEvent(contextFor(w, 'github'), body, {
      'x-hub-signature-256': sign(body),
      'x-github-event': 'pull_request',
      'x-github-delivery': '72d3162e-cc78-11e3-81ab-4c9367dc0958',
    });
    expect(answer.status).toBe(401);
    expect(answer.body.reason).toBe('intake-signature-invalid');
  });
});

describe('WF-09 paused or disabled bot is answered 200 and starts nothing', () => {
  it('answers an event for a paused bot with 200 and enqueues nothing', () => {
    const w = eventWorld();
    setSwitch(w.stateRoot, IDENTITY, 'review-bot', 'paused');
    const body = fixture('clickup-task-status.json');

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.status).toBe(200);
    expect(answer.body.bots).toEqual([{ botId: 'review-bot', outcome: 'paused', requestId: null }]);
    expect(inbox(w)).toEqual([]);
  });

  it('answers an event for a disabled bot with 200 and enqueues nothing', () => {
    const w = eventWorld();
    setSwitch(w.stateRoot, IDENTITY, 'review-bot', 'disabled');
    const body = fixture('clickup-task-status.json');

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.status).toBe(200);
    expect(answer.body.bots).toEqual([{ botId: 'review-bot', outcome: 'disabled', requestId: null }]);
    expect(inbox(w)).toEqual([]);
  });
});

describe('WF-09 secret value stays out of every line', () => {
  it('reads the secret from the vault by name, binds loopback and never prints the value', async () => {
    const VALUE = 'planted-intake-secret-9c4b';
    const w = eventWorld();
    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: defaultSecretName('clickup'),
      value: VALUE,
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);

    const lines: string[] = [];
    const texts: string[] = [];
    const started = await startIntake({
      provider: 'clickup',
      checkoutRoot: w.checkoutRoot,
      port: 0,
      env: w.env,
      now: () => NOW,
      log: (line) => {
        lines.push(line);
      },
    });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    const server = started.value;

    try {
      expect(server.host).toBe(INTAKE_HOST);
      expect(server.host).toBe('127.0.0.1');
      expect(server.headersTimeout).toBe(10_000);
      expect(server.requestTimeout).toBe(30_000);
      const base = `http://127.0.0.1:${server.port}`;

      const health = await fetch(`${base}/healthz`);
      const healthText = await health.text();
      texts.push(healthText);
      expect(health.status).toBe(200);
      expect(JSON.parse(healthText)).toEqual({ ok: true });

      const body = fixture('clickup-task-status.json');
      // A Buffer is a view over a possibly shared buffer, which the fetch body type refuses, so the bytes are copied into a plain view.
      const sent = new Uint8Array(body);
      const good = await fetch(base + '/', { method: 'POST', body: sent, headers: { 'x-signature': sign(body, VALUE) } });
      const goodText = await good.text();
      texts.push(goodText);
      expect(good.status).toBe(200);
      const answered = JSON.parse(goodText) as { bots: Array<{ outcome: string }> };
      expect(answered.bots[0]?.outcome).toBe('enqueued');

      const bad = await fetch(base + '/', { method: 'POST', body: sent, headers: { 'x-signature': sign(body, 'wrong-secret') } });
      texts.push(await bad.text());
      expect(bad.status).toBe(401);

      const big = await fetch(base + '/', { method: 'POST', body: new Uint8Array(1_048_577), headers: { 'x-signature': '0'.repeat(64) } });
      texts.push(await big.text());
      expect(big.status).toBe(413);

      const missing = await fetch(`${base}/nope`);
      texts.push(await missing.text());
      expect(missing.status).toBe(404);
    } finally {
      await server.close();
    }

    expect(lines).toContain('intake: clickup GET - 404 intake-not-found');
    for (const entry of lines) expect(entry).not.toContain('/nope');

    for (const entry of [...lines, ...texts]) expect(entry).not.toContain(VALUE);
    expect(lines.some((line) => line.includes('listening on 127.0.0.1:'))).toBe(true);
  });

  it('refuses to start when the named secret is not in the vault', async () => {
    const w = eventWorld();

    const started = await startIntake({ provider: 'clickup', checkoutRoot: w.checkoutRoot, port: 0, secretName: 'missing-secret', env: w.env });
    expect(started.ok).toBe(false);
    if (started.ok) throw new Error('intake started with no stored secret');
    expect(started.reason).toBe('secret-unknown');
  });

  it('refuses to start when the stored secret is empty', async () => {
    const w = eventWorld();
    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: defaultSecretName('clickup'),
      value: 'to-be-emptied',
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);
    writeFileSync(join(identityStatePaths(w.stateRoot, IDENTITY).secrets, 'clickup-webhook.value'), '');

    const started = await startIntake({ provider: 'clickup', checkoutRoot: w.checkoutRoot, port: 0, env: w.env });
    if (started.ok) await started.value.close();
    expect(started.ok).toBe(false);
    if (started.ok) throw new Error('intake started with an empty stored secret');
    expect(started.reason).toBe('secret-empty');
  });
});

describe('WF-18 listener prunes old seen markers when it starts', () => {
  it('removes a Linear marker older than seenMarkerDays as the listener starts', async () => {
    const w = eventWorld();
    writeConfig(w.checkoutRoot, { identity: IDENTITY, retention: { seenMarkerDays: 1 } });

    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: defaultSecretName('clickup'),
      value: 'prune-test-secret',
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);

    const old = buildRequest({
      workflowId: 'review-bot',
      source: 'linear',
      eventId: 'dlv-old',
      prompt: 'p',
      target: { identity: IDENTITY, path: w.checkoutRoot },
      now: new Date(Date.now() - 2 * 86_400_000),
    });
    expect(old.ok).toBe(true);
    if (!old.ok) throw new Error(old.reason);
    const queued = enqueueRequest(w.stateRoot, old.value);
    expect(queued.ok).toBe(true);
    if (!queued.ok) throw new Error(queued.reason);
    expect(queued.value.status).toBe('enqueued');

    const marker = join(queueFolders(w.stateRoot, IDENTITY).seen, eventDigest('review-bot', old.value.idempotencyKey));
    expect(existsSync(marker)).toBe(true);

    const lines: string[] = [];
    const started = await startIntake({
      provider: 'clickup',
      checkoutRoot: w.checkoutRoot,
      port: 0,
      env: w.env,
      log: (line) => {
        lines.push(line);
      },
    });
    expect(started.ok).toBe(true);
    if (!started.ok) throw new Error(started.reason);
    try {
      expect(existsSync(marker)).toBe(false);
      expect(lines).toContain('intake: pruned 1 seen markers');
    } finally {
      await started.value.close();
    }
  });
});

describe('WF-09 intake job installs kept alive and never holds the secret', () => {
  it('installs intake:clickup as a held kept-alive job that names the provider and never the secret value', () => {
    const VALUE = 'planted-job-secret-3d71';
    const w = intakeInstallWorld();
    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: defaultSecretName('clickup'),
      value: VALUE,
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);

    const label = buildIntakeLabel(IDENTITY, 'clickup');
    if (!label.ok) throw new Error(label.reason);

    const result = installSchedule(w.input('intake:clickup'));
    if (!result.ok) throw new Error(`${result.reason}: ${result.detail ?? ''}`);
    expect(result.value.labels).toEqual([label.value]);
    expect(result.value.hold).toBe('first-install');

    const job = plistJson(result.value.plistPaths[0] as string);
    expect(job.Label).toBe(label.value);
    expect(job.KeepAlive).toBe(true);
    expect(job.RunAtLoad).toBe(true);
    expect(job.ThrottleInterval).toBe(LISTEN_THROTTLE_SECONDS);
    expect(job.StartCalendarInterval).toBeUndefined();
    const args = job.ProgramArguments as string[];
    expect(args.slice(2)).toEqual(['intake', 'listen', 'clickup', '--port', '47800', '--repo', w.checkoutRoot, '--skilled-tree', w.skilledTree]);

    const record = readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup');
    expect(record).toMatchObject({ agent: 'intake', botId: 'intake:clickup', labels: [label.value] });

    expect(readFileSync(result.value.plistPaths[0] as string, 'utf8')).not.toContain(VALUE);
    expect(JSON.stringify(record)).not.toContain(VALUE);
    expect(JSON.stringify(w.scheduler.calls)).not.toContain(VALUE);

    const removed = uninstallSchedule(w.input('intake:clickup'));
    if (!removed.ok) throw new Error(`${removed.reason}: ${removed.detail ?? ''}`);
    expect(removed.value.removed).toEqual([label.value]);
    expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')).toBeNull();
  });

  it('records the port an install names and passes it to the listener', () => {
    const w = intakeInstallWorld();
    const result = installSchedule({ ...w.input('intake:clickup'), port: 47901 });
    if (!result.ok) throw new Error(`${result.reason}: ${result.detail ?? ''}`);

    expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')?.port).toBe(47901);
    const args = plistJson(result.value.plistPaths[0] as string).ProgramArguments as string[];
    expect(args[args.indexOf('--port') + 1]).toBe('47901');
  });

  it('keeps the recorded port when a reinstall names none', () => {
    const w = intakeInstallWorld();
    const first = installSchedule({ ...w.input('intake:clickup'), port: 47902 });
    if (!first.ok) throw new Error(`${first.reason}: ${first.detail ?? ''}`);

    const again = installSchedule(w.input('intake:clickup'));
    if (!again.ok) throw new Error(`${again.reason}: ${again.detail ?? ''}`);

    expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')?.port).toBe(47902);
    const args = plistJson(again.value.plistPaths[0] as string).ProgramArguments as string[];
    expect(args[args.indexOf('--port') + 1]).toBe('47902');
  });

  it('binds the default port on a first install and over a record that holds none', () => {
    const w = intakeInstallWorld();
    const first = installSchedule(w.input('intake:clickup'));
    if (!first.ok) throw new Error(`${first.reason}: ${first.detail ?? ''}`);
    expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')?.port).toBe(47800);

    // A record written before the port field existed carries none, so the reinstall has to fall back to the default.
    const path = installFile(w.stateRoot, IDENTITY, 'intake.clickup');
    const { port: _port, ...old } = JSON.parse(readFileSync(path, 'utf8')) as Record<string, unknown>;
    writeFileSync(path, JSON.stringify(old));

    const again = installSchedule(w.input('intake:clickup'));
    if (!again.ok) throw new Error(`${again.reason}: ${again.detail ?? ''}`);
    const args = plistJson(again.value.plistPaths[0] as string).ProgramArguments as string[];
    expect(args[args.indexOf('--port') + 1]).toBe('47800');
  });

  it('refuses a port another installed intake job holds and writes nothing', () => {
    const w = intakeInstallWorld();
    const first = installSchedule({ ...w.input('intake:clickup'), port: 47903 });
    if (!first.ok) throw new Error(`${first.reason}: ${first.detail ?? ''}`);

    const taken = installSchedule({ ...w.input('intake:linear'), port: 47903 });
    expect(taken.ok).toBe(false);
    if (taken.ok) throw new Error('a second intake job took a port another job holds');
    expect(taken.reason).toBe('intake-port-taken');
    expect(taken.detail).toContain(`${IDENTITY} intake:clickup`);
    expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:linear')).toBeNull();

    // A record with no port holds the default, so a default install clashes with it.
    const ownFile = installFile(w.stateRoot, IDENTITY, 'intake.clickup');
    const stripped = JSON.parse(readFileSync(ownFile, 'utf8')) as Record<string, unknown>;
    delete stripped.port;
    writeFileSync(ownFile, JSON.stringify(stripped));
    const fallback = installSchedule(w.input('intake:linear'));
    expect(fallback.ok).toBe(false);
    if (fallback.ok) throw new Error('a default install took the port a record with no port holds');
    expect(fallback.reason).toBe('intake-port-taken');
    expect(fallback.detail).toContain(`port 47800 is held by ${IDENTITY} intake:clickup`);

    // Two repositories under one state root share the machine's ports, so another identity's record counts too.
    const file = installFile(w.stateRoot, 'other/repo', 'intake.github');
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify({ schemaVersion: 1, agent: 'intake', botId: 'intake:github', identity: 'other/repo', port: 47904 }));
    const other = installSchedule({ ...w.input('intake:linear'), port: 47904 });
    expect(other.ok).toBe(false);
    if (other.ok) throw new Error('an intake job took a port another repository holds');
    expect(other.reason).toBe('intake-port-taken');
    expect(other.detail).toContain('other/repo intake:github');

    // A record that does not read as an object is skipped, never thrown on.
    const blank = installFile(w.stateRoot, 'other/repo', 'intake.linear');
    writeFileSync(blank, 'null');
    const past = installSchedule({ ...w.input('intake:linear'), port: 47905 });
    if (!past.ok) throw new Error(`${past.reason}: ${past.detail ?? ''}`);

    // A job never clashes with itself, so a reinstall on its own port is fine.
    const again = installSchedule({ ...w.input('intake:clickup'), port: 47903 });
    if (!again.ok) throw new Error(`${again.reason}: ${again.detail ?? ''}`);
  });

  it('refuses the ports the Signal daemon and the WhatsApp listener bind, writing nothing', () => {
    const w = intakeInstallWorld();
    const reserved: Array<[number, string]> = [[8080, 'the Signal daemon'], [8787, 'the WhatsApp listener']];
    for (const [port, holder] of reserved) {
      const result = installSchedule({ ...w.input('intake:clickup'), port });
      expect(result.ok).toBe(false);
      if (result.ok) throw new Error(`an intake job took the port ${holder} binds`);
      expect(result.reason).toBe('intake-port-taken');
      expect(result.detail).toContain(`port ${port} is held by ${holder}`);
      expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')).toBeNull();
    }
    expect(w.scheduler.calls).toEqual([]);
  });

  it('refuses an out-of-range port and a port on a job that is not an intake, writing nothing', () => {
    const w = intakeInstallWorld();
    for (const port of [80, 65536, 47900.5]) {
      const result = installSchedule({ ...w.input('intake:clickup'), port });
      expect(result.ok).toBe(false);
      if (result.ok) throw new Error(`an intake job took the port ${port}`);
      expect(result.reason).toBe('intake-port-invalid');
      expect(readInstallRecord(w.stateRoot, IDENTITY, 'intake:clickup')).toBeNull();
    }

    const misplaced = installSchedule({ ...w.input('drain'), port: 47901 });
    expect(misplaced.ok).toBe(false);
    if (misplaced.ok) throw new Error('a drain job took a port');
    expect(misplaced.reason).toBe('intake-port-invalid');
  });

  it('refuses a plain reinstall over a recorded port out of range and leaves the job file alone', () => {
    const w = intakeInstallWorld();
    const first = installSchedule({ ...w.input('intake:clickup'), port: 47906 });
    if (!first.ok) throw new Error(`${first.reason}: ${first.detail ?? ''}`);
    const plistPath = first.value.plistPaths[0] as string;
    const before = readFileSync(plistPath, 'utf8');
    // A recorded port is data a hand edit can break, so it is checked like a typed one.
    const ownFile = installFile(w.stateRoot, IDENTITY, 'intake.clickup');
    const tampered = JSON.parse(readFileSync(ownFile, 'utf8')) as Record<string, unknown>;
    tampered.port = 80;
    writeFileSync(ownFile, JSON.stringify(tampered));
    const again = installSchedule(w.input('intake:clickup'));
    expect(again.ok).toBe(false);
    if (again.ok) throw new Error('a plain reinstall took a recorded port out of range');
    expect(again.reason).toBe('intake-port-invalid');
    expect(readFileSync(plistPath, 'utf8')).toBe(before);
  });

  it('parses the intake label back to its provider and refuses a provider the intake does not serve', () => {
    const label = buildIntakeLabel(IDENTITY, 'linear');
    if (!label.ok) throw new Error(label.reason);
    expect(parseLabel(label.value)).toEqual({ ok: true, value: { kind: 'intake', identity: IDENTITY, provider: 'linear' } });

    expect(buildIntakeLabel(IDENTITY, 'gitlab')).toMatchObject({ ok: false, reason: 'intake-provider-invalid' });
    expect(installSchedule(intakeInstallWorld().input('intake:gitlab'))).toMatchObject({ ok: false, reason: 'intake-provider-invalid' });
  });
});

describe('WF-17 poll reconcile shares one key with the webhook', () => {
  const RECONCILE_BOT = [
    '---',
    'id: reconcile-bot',
    'routine:',
    '  what: review a task that reached code review',
    '  starts:',
    '    - {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}',
    '    - {kind: cron, expression: "*/30 * * * *"}',
    '  does: act',
    'runtime: {kind: cli-codex}',
    'budget: {maxIterations: 2, timeoutSeconds: 60}',
    'isolation: shared',
    'delivery: local-only',
    'version: 1.0.0.0',
    '---',
    'Review the task the event names and write nothing outside reviews/.',
  ].join('\n');

  /** The entry a poll finds for the same status move the recorded webhook fixture describes. */
  const ENTRY = { taskId: '1vj37mc', status: 'code review', enteredAt: 1642734631523 };

  /** A temp world whose checkout holds the one bot that opts into the poll with a cron start beside its event start. */
  function reconcileWorld(): BotWorld {
    const world = botWorld();
    writeBot(world, 'reconcile-bot', RECONCILE_BOT);
    return world;
  }

  it('webhook first then poll yields one request and one duplicate', () => {
    const w = reconcileWorld();
    const body = fixture('clickup-task-status.json');

    const hook = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(hook.body.bots).toEqual([{ botId: 'reconcile-bot', outcome: 'enqueued', requestId: expect.any(String) }]);

    const polled = reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY]);
    expect(polled).toEqual({
      ok: true,
      value: [{ botId: 'reconcile-bot', eventId: 'status:1vj37mc:1642734631523', outcome: 'duplicate', requestId: expect.any(String) }],
    });

    const waiting = inbox(w);
    expect(waiting).toHaveLength(1);
    const stored = JSON.parse(readFileSync(join(queuePaths(w.stateRoot, IDENTITY).inbox, waiting[0]), 'utf8')) as Record<string, unknown>;
    expect(stored.idempotencyKey).toBe('clickup:7fa3ec74-69a8-4530-a251-8a13730bd204:2800763136717140857');
  });

  it('poll first then webhook yields one request and one duplicate', () => {
    const w = reconcileWorld();

    const polled = reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY]);
    expect(polled).toEqual({
      ok: true,
      value: [{ botId: 'reconcile-bot', eventId: 'status:1vj37mc:1642734631523', outcome: 'enqueued', requestId: expect.any(String) }],
    });

    const waiting = inbox(w);
    expect(waiting).toHaveLength(1);
    const stored = JSON.parse(readFileSync(join(queuePaths(w.stateRoot, IDENTITY).inbox, waiting[0]), 'utf8')) as Record<string, unknown>;
    expect(stored.idempotencyKey).toBe('clickup:status:1vj37mc:1642734631523');
    expect(stored.source).toBe('clickup');
    expect(stored.prompt).toBe('event: taskStatusUpdated\ntask_id: 1vj37mc');

    const body = fixture('clickup-task-status.json');
    const hook = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(hook.body.bots).toEqual([{ botId: 'reconcile-bot', outcome: 'duplicate', requestId: expect.any(String) }]);
    expect(inbox(w)).toHaveLength(1);
  });

  it('releases the status-entry marker when the enqueue fails, so the retry enqueues', () => {
    const w = reconcileWorld();
    const body = fixture('clickup-task-status.json');
    const tmp = queueFolders(w.stateRoot, IDENTITY).tmp;

    chmodSync(tmp, 0o500);
    try {
      let refused = false;
      try {
        const failed = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
        refused = failed.status !== 200;
      } catch {
        refused = true;
      }
      expect(refused).toBe(true);
      expect(inbox(w)).toEqual([]);
    } finally {
      chmodSync(tmp, 0o700);
    }

    const hook = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(hook.body.bots).toEqual([{ botId: 'reconcile-bot', outcome: 'enqueued', requestId: expect.any(String) }]);
    expect(inbox(w)).toHaveLength(1);
  });

  it('releases the status-entry marker when the enqueue returns a refusal', () => {
    const w = reconcileWorld();
    const body = fixture('clickup-task-status.json');
    const inboxDir = queueFolders(w.stateRoot, IDENTITY).inbox;

    // A read-only inbox lets the temp write and both markers land, so the refusal comes from the final rename and not from a throw.
    chmodSync(inboxDir, 0o500);
    try {
      const refused = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
      expect(refused).toEqual({ status: 500, body: { ok: false, reason: 'intake-enqueue-failed' } });
    } finally {
      chmodSync(inboxDir, 0o700);
    }

    expect(readdirSync(queueFolders(w.stateRoot, IDENTITY).seen)).toHaveLength(1);
    expect(reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY])).toEqual({
      ok: true,
      value: [{ botId: 'reconcile-bot', eventId: 'status:1vj37mc:1642734631523', outcome: 'enqueued', requestId: expect.any(String) }],
    });
    expect(inbox(w)).toHaveLength(1);
  });

  it('reconciles only a bot that declares a cron start beside its event start', () => {
    const w = eventWorld();

    expect(reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY])).toEqual({ ok: true, value: [] });
    expect(inbox(w)).toEqual([]);
  });

  it('skips an entry that does not match or is out of shape', () => {
    const w = reconcileWorld();

    const polled = reconcileStatusEntries(contextFor(w, 'clickup'), [
      { ...ENTRY, status: 'to do' },
      { ...ENTRY, taskId: 'a/b' },
      { ...ENTRY, enteredAt: -1 },
      { ...ENTRY, enteredAt: 1.5 },
    ]);
    expect(polled).toEqual({ ok: true, value: [] });
    expect(inbox(w)).toEqual([]);

    expect(statusEntryEventId('1vj37mc', '1642734631523')).toBe('status:1vj37mc:1642734631523');
    expect(statusEntryEventId('1vj37mc', 1642734631523)).toBe('status:1vj37mc:1642734631523');
  });

  it('answers a paused bot without enqueueing', () => {
    const w = reconcileWorld();
    setSwitch(w.stateRoot, IDENTITY, 'reconcile-bot', 'paused');

    const polled = reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY]);
    expect(polled).toEqual({
      ok: true,
      value: [{ botId: 'reconcile-bot', eventId: 'status:1vj37mc:1642734631523', outcome: 'paused', requestId: null }],
    });
    expect(inbox(w)).toEqual([]);
  });

  it('claims the status-entry marker for a status move', () => {
    const w = reconcileWorld();
    const body = fixture('clickup-task-status.json');

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.body.bots).toEqual([{ botId: 'reconcile-bot', outcome: 'enqueued', requestId: expect.any(String) }]);
    // The request's own marker and the status-entry marker, so the poll leg meets the same key.
    expect(readdirSync(queueFolders(w.stateRoot, IDENTITY).seen)).toHaveLength(2);
  });

  it('claims no status-entry marker for a ClickUp event that is not a status move', () => {
    const w = reconcileWorld();
    writeBot(
      w,
      'any-update-bot',
      RECONCILE_BOT.replace('id: reconcile-bot', 'id: any-update-bot').replace(
        '    - {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}',
        '    - {kind: event, source: clickup, events: [taskUpdated]}',
      ),
    );
    const payload = JSON.parse(fixture('clickup-task-status.json').toString('utf8')) as Record<string, unknown>;
    payload.event = 'taskUpdated';
    const body = Buffer.from(JSON.stringify(payload));

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.body.bots).toEqual([{ botId: 'any-update-bot', outcome: 'enqueued', requestId: expect.any(String) }]);
    // A status move is the only event that claims the shared key, so this one leaves the request's own marker alone.
    expect(readdirSync(queueFolders(w.stateRoot, IDENTITY).seen)).toHaveLength(1);
  });

  it('claims no status-entry marker when the first history item is not the status field', () => {
    const w = reconcileWorld();
    const payload = JSON.parse(fixture('clickup-task-status.json').toString('utf8')) as {
      history_items: Array<{ field: string; after: { status: string } }>;
    };
    payload.history_items[0].field = 'priority';
    const body = Buffer.from(JSON.stringify(payload));

    const answer = handleIntakeEvent(contextFor(w, 'clickup'), body, { 'x-signature': sign(body) });
    expect(answer.body.bots).toEqual([{ botId: 'reconcile-bot', outcome: 'enqueued', requestId: expect.any(String) }]);
    // The status it entered still matches the start's filter, so only the marker count separates this from a real status move.
    expect(readdirSync(queueFolders(w.stateRoot, IDENTITY).seen)).toHaveLength(1);
  });

  it('answers a disabled bot without enqueueing', () => {
    const w = reconcileWorld();
    setSwitch(w.stateRoot, IDENTITY, 'reconcile-bot', 'disabled');

    const polled = reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY]);
    expect(polled).toEqual({
      ok: true,
      value: [{ botId: 'reconcile-bot', eventId: 'status:1vj37mc:1642734631523', outcome: 'disabled', requestId: null }],
    });
    expect(inbox(w)).toEqual([]);
  });

  it('reads the API token from the vault by name and hands it only to the fetch seam', async () => {
    const TOKEN = 'planted-poll-token-7e2a';
    const w = reconcileWorld();
    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: DEFAULT_POLL_TOKEN_NAME,
      value: TOKEN,
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);

    const tokens: string[] = [];
    const result = await pollIntake({
      provider: 'clickup',
      checkoutRoot: w.checkoutRoot,
      env: w.env,
      now: () => NOW,
      fetchEntries: async (token) => {
        tokens.push(token);
        return [ENTRY];
      },
    });
    expect(result).toMatchObject({ ok: true, value: [{ botId: 'reconcile-bot', outcome: 'enqueued' }] });
    expect(tokens).toEqual([TOKEN]);

    const waiting = inbox(w);
    expect(waiting).toHaveLength(1);
    expect(readFileSync(join(queuePaths(w.stateRoot, IDENTITY).inbox, waiting[0]), 'utf8')).not.toContain(TOKEN);
  });

  it('refuses a poll with no token and never calls the provider', async () => {
    const w = reconcileWorld();
    let calls = 0;

    const result = await pollIntake({
      provider: 'clickup',
      checkoutRoot: w.checkoutRoot,
      env: w.env,
      now: () => NOW,
      fetchEntries: async () => {
        calls += 1;
        return [ENTRY];
      },
    });
    expect(result.ok).toBe(false);
    expect(calls).toBe(0);
    expect(inbox(w)).toEqual([]);
  });

  it('answers a failed provider call with a bare refusal', async () => {
    const w = reconcileWorld();
    const stored = setSecret({
      stateRoot: w.stateRoot,
      identity: IDENTITY,
      name: DEFAULT_POLL_TOKEN_NAME,
      value: 'planted-poll-token-8b3c',
      store: 'file',
      setBy: null,
    });
    expect(stored.ok).toBe(true);

    const result = await pollIntake({
      provider: 'clickup',
      checkoutRoot: w.checkoutRoot,
      env: w.env,
      now: () => NOW,
      fetchEntries: async () => {
        throw new Error('provider said planted-detail-31f');
      },
    });
    expect(result).toEqual({ ok: false, reason: 'intake-poll-failed' });
    expect(inbox(w)).toEqual([]);
  });

  it('lists the cron start of each bot that polls, once', () => {
    const w = reconcileWorld();
    expect(pollStartExpressions(w.checkoutRoot, 'clickup')).toEqual(['*/30 * * * *']);

    writeBot(w, 'second-poller', RECONCILE_BOT.replace('id: reconcile-bot', 'id: second-poller').replace('*/30 * * * *', '0 * * * *'));
    writeBot(w, 'same-cadence', RECONCILE_BOT.replace('id: reconcile-bot', 'id: same-cadence'));
    expect(pollStartExpressions(w.checkoutRoot, 'clickup')).toEqual(['*/30 * * * *', '0 * * * *']);

    // The fixture bots declare no cron start, so a world of them alone polls nothing.
    expect(pollStartExpressions(botWorld().checkoutRoot, 'clickup')).toEqual([]);
  });

  it('leaves a bot whose poll start breaks the floor out of the poll', () => {
    const w = botWorld();
    writeBot(w, 'reconcile-bot', RECONCILE_BOT.replace('*/30 * * * *', '* * * * *'));

    expect(pollStartExpressions(w.checkoutRoot, 'clickup')).toEqual([]);
    expect(reconcileStatusEntries(contextFor(w, 'clickup'), [ENTRY])).toEqual({ ok: true, value: [] });
    expect(inbox(w)).toEqual([]);
  });
});
