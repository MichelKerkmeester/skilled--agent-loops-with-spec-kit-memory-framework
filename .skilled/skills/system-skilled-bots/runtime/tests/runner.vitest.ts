// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Runner Tests
// ───────────────────────────────────────────────────────────────────
//
// What a bot run proves: the happy path, the refusals before dispatch, the
// stops during dispatch, the state a run cannot reach and the lineage
// folder cleanup.

import { chmodSync, existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { buildExecutorDispatchEnv } from '../../../system-deep-loop/runtime/lib/deep-loop/executor-audit.js';
import { parseExecutorConfig } from '../../../system-deep-loop/runtime/lib/deep-loop/executor-config.js';
import { RUN_MARKER_ENV } from '../lib/dispatch.js';
import { listNeedsYouItems } from '../lib/needs-you.js';
import { EXIT_CODES, exitCodeFor, generationStampFile, leaseFile, leaseKey, runBot } from '../lib/runner.js';
import { openResultLedger, sendResultEvent } from '../lib/result-ledger.js';
import { EMPTY_ROUTINE_STATE, fatigueQuestion, readRoutineState, writeRoutineState } from '../lib/routine-state.js';
import { setSecret } from '../lib/secrets.js';
import { ensureIdentityState, identityStatePaths, receiptFolder, sharedStatePaths } from '../lib/state-root.js';
import { readSwitch, setSwitch } from '../lib/switches.js';
import { cleanupTemp } from './support.js';
import { botWorld, filesUnder, IDENTITY, runCli, stubReceipt, stubRunCount, writeBot } from './runner-support.js';
import { writeRecord } from './status-support.js';
import { leases, record, speak } from './runner-case-support.js';

// The audited runner returns 0 or the recursion guard's own code, so a test
// that needs another non-zero exit forces it here and every other test
// delegates to the real runner.
const audited = vi.hoisted(() => ({ forcedExit: null as number | null }));

vi.mock('../../../system-deep-loop/runtime/lib/deep-loop/executor-audit.js', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../../system-deep-loop/runtime/lib/deep-loop/executor-audit.js')>();
  return {
    ...actual,
    runAuditedExecutorCommand: (input: Parameters<typeof actual.runAuditedExecutorCommand>[0]) => {
      const exit = actual.runAuditedExecutorCommand(input);
      return audited.forcedExit ?? exit;
    },
  };
});

afterEach(() => {
  audited.forcedExit = null;
  cleanupTemp();
});

/** A routine bot that runs by hand and checks its outcome with the given command. */
function routineBot(id: string, untilCheck: string): string {
  return ['---', `id: ${id}`, 'routine:', '  what: the tidy notes', '  starts:', '    - {kind: manual}', '  does: act', '  until: the notes are tidy', `  until_check: ${untilCheck}`, 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Tidy the notes folder.', ''].join('\n');
}

describe('manual run, happy path', () => {
  it('dispatches once through the stub and leaves one terminal record pointing at its run folder', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok'));
    expect(outcome.kind).toBe('completed');
    expect(exitCodeFor(outcome)).toBe(0);
    expect(stubRunCount(world)).toBe(1);

    const rec = record(world, outcome);
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).records)).toEqual([`${outcome.runId}.json`]);
    expect(rec.exit).toMatchObject({ reason: 'converged', class: null, needsYouItemId: null });
    expect(rec.posture).toEqual({ isolation: 'shared', sandbox: 'workspace-write', executorKind: 'cli-codex', model: null, apps: [], secretsUsed: [] });
    expect(rec.request.leaseNonce).toEqual(expect.any(String));
    expect(rec.request.resultEventId).toBe(`${outcome.runId}:result`);
    expect(rec.budget.measured.costUsd).toBeNull();
    expect(rec.delivery).toEqual([{ channel: 'local-only', target: 'local', state: 'not-attempted', evidence: null }]);

    const folder = rec.evidence.runFolder;
    expect(folder.startsWith(join(world.skilledTree, '.skilled', 'skills', '.state', 'system-skilled-bots'))).toBe(true);
    for (const pointer of [rec.evidence.ledgerDir, rec.evidence.observabilityStream]) {
      expect(pointer?.startsWith(folder)).toBe(true);
      expect(existsSync(pointer as string)).toBe(true);
    }
    // Receipts sit under the user-level state root, and the run folder holds none.
    expect(rec.evidence.receiptDir).toBe(receiptFolder(world.stateRoot, IDENTITY, outcome.runId as string));
    expect(readdirSync(rec.evidence.receiptDir as string).sort()).toEqual([
      `dispatch-${outcome.runId}.completion.json`,
      `dispatch-${outcome.runId}.intent.json`,
    ]);
    expect(filesUnder(folder).some((file) => file.includes('receipt'))).toBe(false);
    expect(leases(world)).toEqual([]);
  });

  it('stores a re-sent result event once, with one receipt pair and no second dispatch', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok'));
    const rec = record(world, outcome);
    const ledger = openResultLedger({
      ledgerDir: rec.evidence.ledgerDir as string,
      authorityRoot: sharedStatePaths(world.stateRoot).authority,
      checkoutRoot: world.checkoutRoot,
    });
    if (!ledger.ok) throw new Error(ledger.reason);
    expect(await ledger.value.storedEventCount()).toBe(1);

    const again = ledger.value.prepare({ runId: outcome.runId as string, botId: 'manual-ok', reason: 'converged', class: null, needsYouItemId: null });
    const resent = await sendResultEvent(ledger.value, again);
    expect(resent).toMatchObject({ ok: true, replayed: true, attempts: 1 });
    expect(await ledger.value.storedEventCount()).toBe(1);
    expect(readdirSync(rec.evidence.receiptDir as string)).toHaveLength(2);
    expect(stubRunCount(world)).toBe(1);
  });

  it('leaves no prompt or command line in the run folder for a kind that takes its prompt on argv', async () => {
    const world = botWorld({ PLANTED_SECRET_KEY: 'not-for-the-child-8812' });
    const outcome = await runBot(world.input('claude-ok'));
    expect(outcome.kind).toBe('completed');
    const seen = stubReceipt(world, outcome.runId as string);
    // The stub got the prompt on argv, so the command line itself carries it.
    expect(seen?.prompt).toContain('CLAUDE-PROMPT-TEXT-4be0');
    const rec = record(world, outcome);
    const runFiles = filesUnder(rec.evidence.runFolder);
    expect(runFiles.length).toBeGreaterThan(2);
    for (const file of runFiles) {
      const text = readFileSync(file, 'utf8');
      expect(text, file).not.toContain('CLAUDE-PROMPT-TEXT-4be0');
      expect(text, file).not.toContain('--permission-mode');
      expect(text, file).not.toContain('not-for-the-child-8812');
    }
    // The receipts that do record the command line sit outside the run folder.
    const receipts = filesUnder(rec.evidence.receiptDir as string);
    expect(receipts).toHaveLength(2);
    expect(receipts.every((file) => !file.startsWith(rec.evidence.runFolder))).toBe(true);
  });

  it('hands the child the exemption, the spec folder, the run marker and only allowlisted keys', async () => {
    const world = botWorld({ PLANTED_SECRET_KEY: 'not-for-the-child-8812', XDG_CONFIG_HOME: '/planted/config' });
    const outcome = await runBot(world.input('manual-ok'));
    if (outcome.runId === null) throw new Error('no run');
    const seen = stubReceipt(world, outcome.runId);
    expect(seen?.prompt).toContain('AI_SESSION_CHILD=1 is set');
    expect(seen?.prompt).toContain('Bound spec folder: specs/demo/001-tidy.');
    expect(seen?.env.AI_SESSION_CHILD).toBe('1');
    expect(seen?.env[RUN_MARKER_ENV]).toBe(outcome.runId);
    expect(seen?.env.PLANTED_SECRET_KEY).toBeUndefined();
    expect(seen?.env.XDG_STATE_HOME).toBeUndefined();
    // The runner never sets the marker on itself, so no other dispatch inherits it.
    expect(process.env[RUN_MARKER_ENV]).toBeUndefined();
    const nonBot = buildExecutorDispatchEnv(parseExecutorConfig({ kind: 'cli-codex' }), { PATH: '/usr/bin' });
    expect(nonBot[RUN_MARKER_ENV]).toBeUndefined();
  });

  it('writes neither the prompt nor a planted environment value into any log it keeps', async () => {
    const world = botWorld({ PLANTED_SECRET_KEY: 'not-for-the-child-8812' });
    const outcome = await runBot(world.input('manual-ok'));
    const rec = record(world, outcome);
    const logs = [...filesUnder(rec.evidence.runFolder), ...filesUnder(identityStatePaths(world.stateRoot, IDENTITY).records)];
    expect(logs.length).toBeGreaterThan(3);
    for (const file of logs) {
      const text = readFileSync(file, 'utf8');
      expect(text, file).not.toContain('FIXTURE-PROMPT-TEXT-7f3a');
      expect(text, file).not.toContain('not-for-the-child-8812');
    }
  });

  it('spends under 2 seconds of its own work before dispatch', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok'));
    const rows = readFileSync(record(world, outcome).evidence.observabilityStream as string, 'utf8')
      .trim()
      .split('\n')
      .map((line) => JSON.parse(line) as { event: string; observed_at_iso: string });
    const at = (event: string) => Date.parse(rows.find((row) => row.event === event)?.observed_at_iso ?? '');
    const beforeDispatchMs = at('dispatching') - at('started');
    expect(beforeDispatchMs).toBeGreaterThanOrEqual(0);
    expect(beforeDispatchMs).toBeLessThan(2000);
  });

  it('runs the bots CLI end to end with exit 0', async () => {
    const world = botWorld();
    const run = runCli(world, ['run', 'manual-ok']);
    expect(run.status).toBe(EXIT_CODES.completed);
    expect(run.stdout).toMatch(/manual-ok run \S+ completed/);
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).records)).toHaveLength(1);
  });

  it('runs the until check after a completed run', async () => {
    const world = botWorld();
    writeBot(world, 'routine-met', routineBot('routine-met', 'test -d bots'));
    writeBot(world, 'routine-open', routineBot('routine-open', 'exit 1'));

    const met = await runBot(world.input('routine-met'));
    expect(met.kind).toBe('completed');
    expect(record(world, met).until).toEqual({ met: true });
    expect(typeof readRoutineState(world.stateRoot, IDENTITY, 'routine-met').state.untilMetAt).toBe('string');
    expect(readSwitch(world.stateRoot, IDENTITY, 'routine-met', 'completed')).not.toBeNull();
    expect(await runBot(world.input('routine-met'))).toMatchObject({ kind: 'refused', cause: 'routine-completed' });

    const open = await runBot(world.input('routine-open'));
    expect(open.kind).toBe('completed');
    expect(record(world, open).until).toEqual({ met: false });
    expect(readRoutineState(world.stateRoot, IDENTITY, 'routine-open').state.untilMetAt).toBeNull();
    expect(readSwitch(world.stateRoot, IDENTITY, 'routine-open', 'completed')).toBeNull();

    const plain = await runBot(world.input('manual-ok'));
    expect(plain.kind).toBe('completed');
    expect(record(world, plain).until).toBeNull();
  });

  it('completed outcome carries the answer text', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak('All tidy.\n') }));
    expect(outcome.kind).toBe('completed');
    if (outcome.kind === 'completed') expect(outcome.answer).toBe('All tidy.\n');
  });

  it('completed outcome answer is the redacted copy', async () => {
    const world = botWorld();
    ensureIdentityState(world.stateRoot, IDENTITY);
    const set = setSecret({ stateRoot: world.stateRoot, identity: IDENTITY, name: 'demo', value: 'skilled-test-value-7f3a', store: 'file', setBy: 'ada' });
    if (!set.ok) throw new Error(set.reason);
    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak('token skilled-test-value-7f3a end\n') }));
    expect(outcome.kind).toBe('completed');
    if (outcome.kind !== 'completed') throw new Error('expected a completed run');
    // The answer is read from the copy the post-run scan already redacted, so a value the
    // child printed never reaches the conversation that quotes it.
    expect(outcome.answer).toContain('[redacted: demo]');
    expect(outcome.answer).not.toContain('skilled-test-value-7f3a');
    expect(record(world, outcome).postRunCauses?.[0]).toMatchObject({ cause: 'secret-in-output' });
  });
});

describe('refusals before dispatch', () => {
  it('refuses disabled, paused, failing and silent prechecks with a record each and no dispatch', async () => {
    const world = botWorld();
    setSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'disabled');
    setSwitch(world.stateRoot, IDENTITY, 'crash', 'paused');
    const cases: Array<[string, string, string]> = [
      ['manual-ok', 'disabled', 'disabled'],
      ['crash', 'paused', 'userPaused'],
      ['failing-precheck', 'precheck-failed', 'precheck-failed'],
      ['silent-precheck', 'precheck-silent', 'precheck-silent'],
    ];
    for (const [bot, cause, reason] of cases) {
      const outcome = await runBot(world.input(bot));
      expect(outcome).toMatchObject({ kind: 'refused', cause });
      expect(exitCodeFor(outcome)).toBe(EXIT_CODES.refused);
      expect(record(world, outcome).exit).toMatchObject({ reason, refusal: { cause } });
    }
    expect(stubRunCount(world)).toBe(0);
    expect(leases(world)).toEqual([]);
  });

  it('ends a timed-out precheck with its whole process group, a background grandchild included', async () => {
    const world = botWorld();
    const pidFile = join(world.home, 'grandchild.pid');
    writeBot(world, 'slow-precheck', [
      '---',
      'id: slow-precheck',
      'trigger: {kind: manual}',
      'runtime: {kind: cli-codex}',
      'isolation: shared',
      `precheck: "sleep 45 & echo $! > ${pidFile}; wait"`,
      '---',
      'Never dispatched: the precheck never finishes.',
      '',
    ].join('\n'));

    const outcome = await runBot(world.input('slow-precheck', { precheckTimeoutMs: 1_000 }));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'precheck-failed' });
    const grandchild = Number(readFileSync(pidFile, 'utf8').trim());
    expect(grandchild).toBeGreaterThan(1);
    const alive = (): boolean => {
      try {
        process.kill(grandchild, 0);
        return true;
      } catch {
        return false;
      }
    };
    const until = Date.now() + 5_000;
    while (alive() && Date.now() < until) await new Promise((done) => setTimeout(done, 50));
    const survived = alive();
    if (survived) process.kill(grandchild, 'SIGKILL');
    expect(survived).toBe(false);
    expect(stubRunCount(world)).toBe(0);
  }, 30_000);

  it('refuses an unhonorable posture before dispatch', async () => {
    const world = botWorld();
    for (const bot of ['weak-write']) {
      const outcome = await runBot(world.input(bot));
      expect(outcome).toMatchObject({ kind: 'refused', cause: 'posture-refused' });
      expect(record(world, outcome).exit).toMatchObject({ reason: 'posture-refused', class: 'author' });
    }
    expect(stubRunCount(world)).toBe(0);
  });

  it('refuses a body that holds a secret value, naming the key only', async () => {
    const world = botWorld({ PLANTED_TOKEN: 'leaky-value-77xq9' });
    writeBot(world, 'leaky', '---\nid: leaky\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nLog in with leaky-value-77xq9.\n');
    const outcome = await runBot(world.input('leaky'));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'body-secret' });
    const rec = record(world, outcome);
    expect(rec.exit.refusal?.detail).toContain('PLANTED_TOKEN');
    expect(JSON.stringify(rec)).not.toContain('leaky-value-77xq9');
    expect(stubRunCount(world)).toBe(0);
  });

  it('refuses an unknown id without a record and a malformed definition with one', async () => {
    const world = botWorld();
    expect(await runBot(world.input('no-such-bot'))).toMatchObject({ kind: 'refused', cause: 'definition-missing', runId: null });
    writeBot(world, 'broken', '---\nid: broken\n---\nNo trigger.\n');
    const malformed = await runBot(world.input('broken'));
    expect(malformed).toMatchObject({ kind: 'refused', cause: 'definition-malformed', detail: 'missing-trigger' });
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).records)).toEqual([`${malformed.runId}.json`]);
  });

  it('gives a refusal and a run failure different CLI exit codes', async () => {
    const world = botWorld();
    setSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'disabled');
    const refused = runCli(world, ['run', 'manual-ok']);
    const failed = runCli(world, ['run', 'crash']);
    expect(refused.status).toBe(EXIT_CODES.refused);
    expect(failed.status).toBe(EXIT_CODES.runFailure);
    expect(refused.status).not.toBe(failed.status);
  });

  it('exits 3 and dispatches nothing when the recursion guard refuses', async () => {
    const world = botWorld({ SPECKIT_CLI_DISPATCH_STACK: 'cli-codex' });
    const outcome = await runBot(world.input('manual-ok'));
    expect(outcome).toMatchObject({ kind: 'failed', class: 'hub', recursionGuard: true });
    expect(exitCodeFor(outcome)).toBe(EXIT_CODES.recursionGuard);
    expect(stubRunCount(world)).toBe(0);
  });

  it('refuses a completed routine', async () => {
    const world = botWorld();
    setSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'completed');
    const done = await runBot(world.input('manual-ok'));
    expect(done).toMatchObject({ kind: 'refused', cause: 'routine-completed' });
    expect(record(world, done).exit).toMatchObject({ reason: 'routine-completed', class: null, refusal: { cause: 'routine-completed' } });
    expect(stubRunCount(world)).toBe(0);

    writeRoutineState(world.stateRoot, IDENTITY, 'crash', { ...EMPTY_ROUTINE_STATE, fatiguedAt: new Date().toISOString(), fatigueItemId: 'old-item' });
    setSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled');
    expect(await runBot(world.input('crash'))).toMatchObject({ kind: 'refused', cause: 'routine-fatigued' });
    expect(stubRunCount(world)).toBe(0);

    // The disabled check reads first, and this bot has no fatigue record.
    setSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'disabled');
    expect(await runBot(world.input('manual-ok'))).toMatchObject({ kind: 'refused', cause: 'disabled' });
  });
});

describe('stops during dispatch', () => {
  it('classes a stuck invocation as a timeout and a budget stop as its own class', async () => {
    const world = botWorld();
    const stuck = await runBot(world.input('stuck'));
    const overBudget = await runBot(world.input('over-budget', { minuteMs: 1500 }));
    expect(record(world, stuck).exit).toMatchObject({ reason: 'timeout', class: 'environment' });
    expect(record(world, overBudget).exit).toMatchObject({ reason: 'maxDurationReached', class: 'budget' });
    expect(leases(world)).toEqual([]);
  }, 30_000);

  it('records a child that exits non-zero as a run failure, dispatched once', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('crash'));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'crash', class: 'environment' });
    expect(stubRunCount(world)).toBe(1);
  });

  it('exits 1 for a failed run whose audited runner exited non-zero', async () => {
    const world = botWorld();
    audited.forcedExit = 1;
    const outcome = await runBot(world.input('crash'));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'crash', recursionGuard: false });
    expect(exitCodeFor(outcome)).toBe(EXIT_CODES.runFailure);
  });

  it('evaluates the fatigue rule after a failed run', async () => {
    const world = botWorld();
    const start = Date.now() - 2 * 60 * 60 * 1000;
    for (let index = 1; index <= 9; index += 1) {
      writeRecord(world.stateRoot, {
        identity: IDENTITY,
        botId: 'crash',
        runId: `old-${String(index).padStart(2, '0')}`,
        dispatchedAt: new Date(start + (index - 1) * 60_000).toISOString(),
        repositoryPath: world.checkoutRoot,
        exit: { reason: 'crash', class: 'environment', needsYouItemId: null, refusal: null },
      });
    }

    const outcome = await runBot(world.input('crash'));
    if (outcome.kind !== 'failed') throw new Error('expected a failed run');
    expect(readSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled')).not.toBeNull();
    const state = readRoutineState(world.stateRoot, IDENTITY, 'crash').state;
    expect(state.fatigueItemId).toBe(outcome.runId);
    expect(typeof state.fatiguedAt).toBe('string');
    const items = listNeedsYouItems(world.stateRoot, IDENTITY).items;
    expect(items).toHaveLength(1);
    expect(items[0]?.item).toMatchObject({ botId: 'crash', id: outcome.runId, runId: outcome.runId, question: fatigueQuestion(10, 'crash'), options: null });

    expect(await runBot(world.input('crash'))).toMatchObject({ kind: 'refused', cause: 'routine-fatigued' });
    expect(stubRunCount(world)).toBe(1);
  }, 30_000);
});

describe('state the run cannot reach', () => {
  it('keeps switches and items out of reach of a child that tampers with everything under the checkout', async () => {
    const world = botWorld();
    setSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled');
    const outcome = await runBot(world.input('tamper'));
    expect(outcome.kind).toBe('completed');
    // The child did write inside the checkout, so it had write access there.
    expect(existsSync(join(world.checkoutRoot, 'needs-you', 'forged.json'))).toBe(true);
    expect(world.stateRoot.startsWith(world.checkoutRoot)).toBe(false);
    expect(await runBot(world.input('crash'))).toMatchObject({ kind: 'refused', cause: 'disabled' });
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou)).toEqual([]);
  });

  it('advances the generation stamp after each record and each item, by rename', async () => {
    const world = botWorld();
    const stamp = () => JSON.parse(readFileSync(generationStampFile(world.stateRoot, IDENTITY), 'utf8')).generation as number;
    await runBot(world.input('manual-ok'));
    expect(stamp()).toBe(1);
    await runBot(world.input('crash'));
    expect(stamp()).toBe(2);
    await runBot(world.input('needs-decision'));
    expect(stamp()).toBe(4);
    const base = identityStatePaths(world.stateRoot, IDENTITY).base;
    expect(readdirSync(base).filter((name) => name.includes('.tmp'))).toEqual([]);
  });

  it('keys the lease by workflow, repository and spec target, never by a checkout path', async () => {
    const world = botWorld();
    const key = leaseKey(IDENTITY, 'manual-ok', 'specs/demo/001-tidy');
    expect(key).toBe('system-skilled-bots|acme/tool|manual-ok|specs/demo/001-tidy');
    expect(key).not.toContain(world.checkoutRoot);
    expect(leaseFile(world.stateRoot, IDENTITY, key).startsWith(identityStatePaths(world.stateRoot, IDENTITY).leases)).toBe(true);
  });
});

function makeOwnerWritable(dir: string): void {
  chmodSync(dir, statSync(dir).mode | 0o700);
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) makeOwnerWritable(join(dir, entry.name));
  }
}

describe('lineage folder cleanup', () => {
  it('completes a read-only Mistral Vibe run whose home holds a read-only folder tree, and removes the lineage folder', async () => {
    const world = botWorld();
    writeBot(world, 'vibe-locked', '---\nid: vibe-locked\ntrigger: {kind: manual}\nruntime: {kind: cli-mistral-vibe, model: deepseek-flash}\nisolation: shared\nsandbox: read-only\n---\nReview the notes.\nSTUB:readonly-tree\n');
    const outcome = await runBot(world.input('vibe-locked'));
    const seen = stubReceipt(world, outcome.runId as string) as { cwd?: string } | null;
    const lineage = seen?.cwd as string;
    try {
      expect(stubRunCount(world)).toBe(1);
      expect(outcome.kind).toBe('completed');
      expect(existsSync(lineage)).toBe(false);
    } finally {
      // A failed cleanup would leave the tree behind and break the temp-folder teardown.
      if (lineage !== undefined && existsSync(lineage)) makeOwnerWritable(lineage);
    }
  });
});
