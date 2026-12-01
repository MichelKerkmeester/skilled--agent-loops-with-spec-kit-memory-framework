// ───────────────────────────────────────────────────────────────────
// MODULE: Event Intake Tests
// ───────────────────────────────────────────────────────────────────
//
// The intake verifies, dedupes and filters provider events in temp worlds,
// signing every body with a test secret so no vault is read and no real one
// is ever needed.

import { createHmac } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { adapterFor } from '../lib/event-adapters.js';
import { defaultSecretName, handleIntakeEvent, INTAKE_HOST, startIntake } from '../lib/event-intake.js';
import { enqueueRequest, queueFolders, queuePaths } from '../lib/request-queue.js';
import { buildRequest, eventDigest } from '../lib/request-record.js';
import { setSecret } from '../lib/secrets.js';
import { identityStatePaths } from '../lib/state-root.js';
import { setSwitch } from '../lib/switches.js';
import { botWorld, IDENTITY, writeBot } from './runner-support.js';
import { cleanupTemp, writeConfig } from './support.js';

import type { IntakeProvider } from '../lib/event-adapters.js';
import type { IntakeContext } from '../lib/event-intake.js';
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
