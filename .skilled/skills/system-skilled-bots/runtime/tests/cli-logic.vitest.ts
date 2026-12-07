// ───────────────────────────────────────────────────────────────────
// MODULE: Run Control And Explain Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// The verbs that end, explain and open a run from the command line: `bots
// stop` ends a live run, `bots activity --explain` says why each of a bot's
// rows is where it is, `bots runs show` prints what one run did, `bots status
// --json` counts the items waiting in other repositories, and a chat message
// sent to a busy bot says it waits instead of ending with no reply.

import { spawn } from 'node:child_process';

import { afterEach, describe, expect, it } from 'vitest';

import { conversationFile, readConversation } from '../lib/conversation.js';
import { writeNeedsYouItem, needsYouExpiry } from '../lib/needs-you.js';
import { requestStop } from '../lib/run-control.js';
import { runBot } from '../lib/runner.js';
import { activityReport } from '../lib/status.js';
import { BOTS_CLI, botWorld, IDENTITY, runCli, waitFor } from './runner-support.js';
import { cleanupTemp } from './support.js';

import type { ConversationMessage } from '../lib/conversation.js';
import type { CommandBuilder } from '../lib/dispatch.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const longRun: CommandBuilder = () => ({ command: process.execPath, args: ['-e', "process.stdout.write('{\"type\":\"assistant\"}\\n'); setTimeout(() => {}, 60_000)"] });

/** Run the CLI without blocking this process, so a run in this process keeps its timers going. */
function cliAsync(world: BotWorld, args: string[]): Promise<{ status: number | null; stdout: string; stderr: string }> {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, [BOTS_CLI, ...args, '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], { cwd: world.checkoutRoot, env: world.env });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk) => {
      stdout += String(chunk);
    });
    child.stderr.on('data', (chunk) => {
      stderr += String(chunk);
    });
    child.on('close', (status) => resolve({ status, stdout, stderr }));
  });
}

function working(world: BotWorld): number {
  const payload = activityReport({ stateRoot: world.stateRoot, now: new Date() });
  if (!payload.ok) return 0;
  return payload.value.groups.find((group) => group.id === 'working')?.rows.length ?? 0;
}

/** The messages a conversation holds, read back the way the transcript reads them. */
function messagesOf(world: BotWorld, conversationId: string): ConversationMessage[] {
  const file = conversationFile(world.stateRoot, IDENTITY, conversationId);
  if (!file.ok) throw new Error(file.reason);
  return readConversation(file.value).messages;
}

describe('bots stop', () => {
  it('says there is nothing to stop for an idle bot and exits 4', () => {
    const world = botWorld();
    const run = runCli(world, ['stop', 'manual-ok']);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain('no-live-run');
  });

  it('ends a live run and says so', async () => {
    const world = botWorld();
    const running = runBot(world.input('manual-ok', { buildCommand: longRun, controlPollMs: 50 }));
    await waitFor(() => working(world) === 1, 20_000);
    const stop = await cliAsync(world, ['stop', 'manual-ok']);
    expect(stop.status, stop.stderr).toBe(0);
    expect(stop.stdout).toMatch(/^bots: manual-ok run \S+ stopped$/m);
    expect(await running).toMatchObject({ kind: 'failed', reason: 'stopped-by-operator' });
  }, 60_000);
});

describe('bots activity --explain', () => {
  it('prints each of the bot\'s rows with its reason and detail', async () => {
    const world = botWorld();
    await runBot(world.input('manual-ok', { buildCommand: () => ({ command: process.execPath, args: ['-e', 'process.exit(1)'] }) }));
    const run = runCli(world, ['activity', '--explain', 'manual-ok']);
    expect(run.status, run.stderr).toBe(0);
    expect(run.stdout).toMatch(/^manual-ok failed \S+ run \S+: crash \(class environment\)$/m);
  }, 60_000);

  it('says when the bot has no rows', () => {
    const world = botWorld();
    const run = runCli(world, ['activity', '--explain', 'manual-ok']);
    expect(run.status).toBe(0);
    expect(run.stdout).toContain('bots: no activity for manual-ok');
  });
});

describe('bots runs show', () => {
  it('prints what one run did, its answer included, and the same as JSON', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: () => ({ command: process.execPath, args: ['-e', "process.stdout.write('Tidied four notes.')"] }) }));
    if (outcome.runId === null) throw new Error('no run id');
    const text = runCli(world, ['runs', 'show', outcome.runId]);
    expect(text.status, text.stderr).toBe(0);
    expect(text.stdout).toContain(`run ${outcome.runId}`);
    expect(text.stdout).toMatch(/^exit converged$/m);
    expect(text.stdout).toContain('Tidied four notes.');
    const json = runCli(world, ['runs', 'show', outcome.runId, '--json']);
    expect(json.status, json.stderr).toBe(0);
    const payload = JSON.parse(json.stdout) as { version: number; run: { runId: string; botId: string; answer: string | null; exit: { reason: string } } };
    expect(payload.run).toMatchObject({ runId: outcome.runId, botId: 'manual-ok', answer: 'Tidied four notes.', exit: { reason: 'converged' } });
  }, 60_000);

  it('refuses a run id no record names', () => {
    const world = botWorld();
    const run = runCli(world, ['runs', 'show', '20261205T000000Z-00000000']);
    expect(run.status).toBe(4);
    expect(run.stderr).toContain('run-unknown');
  });
});

describe('bots status counts what waits elsewhere', () => {
  it('counts open items of other identities and never names their questions', () => {
    const world = botWorld();
    const created = new Date();
    for (const id of ['other-1', 'other-2']) {
      const written = writeNeedsYouItem(world.stateRoot, {
        id,
        runId: id,
        botId: 'remote-bot',
        identity: 'other/repo',
        question: 'Ship the private roadmap?',
        options: null,
        createdAt: created.toISOString(),
        expiresAt: needsYouExpiry(created, 7),
        evidence: [],
        prompt: 'x',
        specFolder: null,
        answer: null,
        resumeRequestId: null,
      });
      if (!written.ok) throw new Error(written.reason);
    }
    const run = runCli(world, ['status', '--json']);
    expect(run.status, run.stderr).toBe(0);
    const payload = JSON.parse(run.stdout) as { checkout: { identity: string; waitingElsewhere: Array<{ identity: string; waiting: number }> } };
    expect(payload.checkout.identity).toBe(IDENTITY);
    expect(payload.checkout.waitingElsewhere).toEqual([{ identity: 'other/repo', waiting: 2 }]);
    expect(JSON.stringify(payload.checkout)).not.toContain('roadmap');
  });
});

describe('a chat message to a busy bot', () => {
  it('says the message waits for the bot instead of ending with no reply', async () => {
    const world = botWorld();
    const running = runBot(world.input('manual-ok', { buildCommand: longRun, controlPollMs: 50 }));
    await waitFor(() => working(world) === 1, 20_000);
    const chat = await cliAsync(world, ['chat', 'manual-ok', '--message', 'Are you there?']);
    requestStop({ stateRoot: world.stateRoot, identity: IDENTITY, botId: 'manual-ok', by: 'ada' });
    await running;
    expect(chat.status).toBe(6);
    expect(chat.stderr).toMatch(/manual-ok is busy with another run; your message waits and runs when it is free/);
    expect(messagesOf(world, 'manual-ok').filter((message) => message.role === 'human').map((message) => message.text)).toEqual(['Are you there?']);
  }, 60_000);
});
