// ───────────────────────────────────────────────────────────────────
// MODULE: Setup Steps Tests
// ───────────────────────────────────────────────────────────────────
//
// Every case runs in a temp state root with fake steps, so no step touches the
// host. The record's shape, its mode and its lock placement are proved here,
// and so is the rule that a run re-checks every step live instead of trusting
// what the record says about the host.

import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { setSecret } from '../lib/secrets.js';
import {
  checkDocument,
  checkExit,
  checkSteps,
  readSetupRecord,
  removalPlan,
  runSteps,
  updateSetupScope,
} from '../lib/setup-steps.js';
import { identityStatePaths, setupFile, setupLockFile } from '../lib/state-root.js';
import { cleanupTemp, tempDir } from './support.js';

import type { CheckRow, SetupRecord, SetupStep, StepApply, StepCheck, StepState } from '../lib/setup-steps.js';

afterEach(cleanupTemp);

const IDENTITY = 'acme/widgets';

const SCOPE = 'channel:telegram';

/** The one clock every case runs with, so a record's stamps are comparable. */
function fixedNow(): Date {
  return new Date('2026-12-01T00:00:00.000Z');
}

/** The record as read, so a case never inlines the refusal check. */
function requireRecord(stateRoot: string): SetupRecord {
  const read = readSetupRecord(stateRoot, IDENTITY);
  if (!read.ok) throw new Error(read.reason);
  return read.value;
}

/**
 * A step whose check and apply are scripted, so the order a run visits steps in
 * and the writes it makes are visible without touching the host. A check takes
 * the next scripted value, and the last one repeats when a step is checked again.
 */
function fakeStep(id: string, checks: StepCheck[], apply: StepApply, calls: string[]): SetupStep {
  return {
    id,
    commands: () => [`run ${id}`],
    check: async () => {
      calls.push(`check:${id}`);
      const next = checks.length > 1 ? checks.shift() : checks[0];
      if (next === undefined) throw new Error(`no-check:${id}`);
      return next;
    },
    apply: async () => {
      calls.push(`apply:${id}`);
      return apply;
    },
  };
}

/** The two steps a telegram setup starts with: the stored token and the channel entry that turns it on. */
function firstSteps(calls: string[]): SetupStep[] {
  return [
    fakeStep(
      'secret:telegram',
      [{ state: 'missing', detail: null }],
      { state: 'done', detail: 'stored telegram', undo: { kind: 'secret', name: 'telegram' } },
      calls,
    ),
    fakeStep('config', [{ state: 'done', detail: null }], { state: 'done', detail: null }, calls),
  ];
}

/** A --check row in the state a case needs, so the report's own rules are read without a step. */
function checkRow(id: string, state: StepState): CheckRow {
  return { id, state, by: null, detail: null, commands: [] };
}

describe('CS-02 the setup record and resume', () => {
  it('writes setup.json at 0600 in the identity folder, with its lock beside it and no value in it', async () => {
    const stateRoot = tempDir('bots-setup-');
    const PLANTED = 'planted-secret-value-7f3a';
    const calls: string[] = [];

    // The secret step really stores the value, so the record's own silence about it
    // is checked against a value the secrets folder does hold.
    const steps: SetupStep[] = [
      {
        id: 'secret:telegram',
        commands: () => ['run secret:telegram'],
        check: async () => {
          calls.push('check:secret:telegram');
          return { state: 'missing', detail: null };
        },
        apply: async () => {
          calls.push('apply:secret:telegram');
          const stored = setSecret({
            stateRoot,
            identity: IDENTITY,
            name: 'telegram',
            value: PLANTED,
            store: 'file',
            setBy: null,
            env: { PATH: '' },
          });
          expect(stored.ok).toBe(true);
          return { state: 'done', detail: 'stored telegram', undo: { kind: 'secret', name: 'telegram' } };
        },
      },
      fakeStep('config', [{ state: 'done', detail: null }], { state: 'done', detail: null }, calls),
    ];

    const outcome = await runSteps({ stateRoot, identity: IDENTITY, scope: SCOPE, steps, now: fixedNow });

    expect(outcome).toEqual({ kind: 'done' });
    expect(calls).toEqual(['check:secret:telegram', 'apply:secret:telegram', 'check:config']);

    const folder = identityStatePaths(stateRoot, IDENTITY).base;
    expect(dirname(setupFile(stateRoot, IDENTITY))).toBe(folder);
    expect(dirname(setupLockFile(stateRoot, IDENTITY))).toBe(folder);
    expect(basename(setupLockFile(stateRoot, IDENTITY))).toBe('setup.lock');
    expect(statSync(setupFile(stateRoot, IDENTITY)).mode & 0o777).toBe(0o600);
    expect(readFileSync(setupFile(stateRoot, IDENTITY), 'utf8')).not.toContain(PLANTED);
    const secrets = identityStatePaths(stateRoot, IDENTITY).secrets;
    const holding = readdirSync(secrets).filter((name) => readFileSync(join(secrets, name), 'utf8').includes(PLANTED));
    expect(holding).toContain('telegram.value');

    const record = requireRecord(stateRoot);
    expect(record.schemaVersion).toBe(1);
    expect(record.scopes[SCOPE]?.steps['secret:telegram']).toMatchObject({
      state: 'done',
      by: 'setup',
      undo: { kind: 'secret', name: 'telegram' },
    });
    expect(record.scopes[SCOPE]?.steps.config).toMatchObject({ state: 'done', by: 'found', undo: null });
  });

  it('resumes at the first step whose live check fails, even when the record says it was done', async () => {
    const stateRoot = tempDir('bots-setup-');

    const first: string[] = [];
    const stopped = await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      now: fixedNow,
      steps: [
        fakeStep(
          'secret:telegram',
          [{ state: 'missing', detail: null }],
          { state: 'done', detail: 'stored telegram', undo: { kind: 'secret', name: 'telegram' } },
          first,
        ),
        fakeStep('probe', [{ state: 'missing', detail: null }], { state: 'failed', detail: 'rejected' }, first),
      ],
    });
    expect(stopped).toEqual({ kind: 'failed', step: 'probe', detail: 'rejected' });
    expect(requireRecord(stateRoot).scopes[SCOPE]?.steps['secret:telegram']).toMatchObject({ state: 'done', by: 'setup' });

    const calls: string[] = [];
    const resumed = await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      now: fixedNow,
      steps: [
        fakeStep(
          'secret:telegram',
          [{ state: 'missing', detail: null }],
          { state: 'done', detail: 'stored telegram', undo: { kind: 'secret', name: 'telegram' } },
          calls,
        ),
        fakeStep('probe', [{ state: 'missing', detail: null }], { state: 'done', detail: null }, calls),
        fakeStep('link', [{ state: 'missing', detail: null }], { state: 'waiting', detail: 'setup-waiting' }, calls),
      ],
    });

    expect(calls).toEqual([
      'check:secret:telegram',
      'apply:secret:telegram',
      'check:probe',
      'apply:probe',
      'check:link',
      'apply:link',
    ]);
    expect(resumed).toEqual({ kind: 'waiting', step: 'link', detail: 'setup-waiting' });
    expect(requireRecord(stateRoot).scopes[SCOPE]?.steps.link).toMatchObject({ state: 'manual' });
  });

  it('stops at the first step that waits and never checks a later step', async () => {
    const stateRoot = tempDir('bots-setup-');
    const calls: string[] = [];

    const outcome = await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      now: fixedNow,
      steps: [
        fakeStep('A', [{ state: 'done', detail: null }], { state: 'done', detail: null }, calls),
        fakeStep('B', [{ state: 'missing', detail: null }], { state: 'waiting', detail: 'setup-waiting' }, calls),
        fakeStep('C', [{ state: 'missing', detail: null }], { state: 'done', detail: null }, calls),
      ],
    });

    expect(outcome).toEqual({ kind: 'waiting', step: 'B', detail: 'setup-waiting' });
    expect(calls).toEqual(['check:A', 'check:B', 'apply:B']);
    expect(calls).not.toContain('check:C');
  });

  it('keeps setup as the author of a step a later check finds done', async () => {
    const stateRoot = tempDir('bots-setup-');
    const undo = { kind: 'job', id: 'listen:telegram' } as const;

    const first: string[] = [];
    await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      now: fixedNow,
      steps: [fakeStep('job:listen:telegram', [{ state: 'missing', detail: null }], { state: 'done', detail: null, undo }, first)],
    });

    const second: string[] = [];
    const outcome = await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      now: fixedNow,
      steps: [fakeStep('job:listen:telegram', [{ state: 'done', detail: null }], { state: 'done', detail: null }, second)],
    });

    expect(outcome).toEqual({ kind: 'done' });
    expect(second).toEqual(['check:job:listen:telegram']);

    const scoped = requireRecord(stateRoot).scopes[SCOPE];
    if (scoped === undefined) throw new Error('setup-scope-missing');
    expect(scoped.steps['job:listen:telegram']).toMatchObject({ state: 'done', by: 'setup', undo });
    expect(removalPlan(scoped, ['job:listen:telegram'])).toEqual([{ id: 'job:listen:telegram', undo }]);
  });

  it('checks without applying or writing', async () => {
    const stateRoot = tempDir('bots-setup-');
    const setup: string[] = [];
    await runSteps({ stateRoot, identity: IDENTITY, scope: SCOPE, steps: firstSteps(setup), now: fixedNow });

    const path = setupFile(stateRoot, IDENTITY);
    const before = readFileSync(path, 'utf8');

    const calls: string[] = [];
    const checked = await checkSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      steps: [
        fakeStep('secret:telegram', [{ state: 'missing', detail: null }], { state: 'done', detail: null }, calls),
        fakeStep('config', [{ state: 'done', detail: null }], { state: 'done', detail: null }, calls),
      ],
    });
    if (!checked.ok) throw new Error(checked.reason);
    const rows = checked.value;

    expect(calls.filter((call) => call.startsWith('apply:'))).toEqual([]);
    expect(readFileSync(path, 'utf8')).toBe(before);
    expect(rows[0]).toMatchObject({ id: 'secret:telegram', state: 'missing', by: 'setup', commands: ['run secret:telegram'] });
    expect(rows[1]).toMatchObject({ id: 'config', state: 'done', by: 'found', commands: [] });
    expect(checkDocument(SCOPE, rows, 'bots channel setup telegram').next).toBe('bots channel setup telegram');
    expect(checkExit(rows)).toBe(1);
  });

  it('exits 0 and names no next step once every row is done or skipped', () => {
    const settled: CheckRow[] = [checkRow('secret:telegram', 'done'), checkRow('config', 'skipped')];

    expect(checkExit(settled)).toBe(0);
    expect(checkDocument(SCOPE, settled, 'x').next).toBeNull();

    // One unsettled row is enough to fail the report and to name the next command.
    const pending: CheckRow[] = [checkRow('secret:telegram', 'done'), checkRow('config', 'missing')];

    expect(checkExit(pending)).toBe(1);
    expect(checkDocument(SCOPE, pending, 'x').next).toBe('x');
  });

  it('refuses a malformed record and runs no step', async () => {
    const stateRoot = tempDir('bots-setup-');
    const path = setupFile(stateRoot, IDENTITY);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, 'not json');

    expect(readSetupRecord(stateRoot, IDENTITY)).toMatchObject({ ok: false, reason: 'setup-record-malformed' });

    const calls: string[] = [];
    const outcome = await runSteps({ stateRoot, identity: IDENTITY, scope: SCOPE, steps: firstSteps(calls), now: fixedNow });

    expect(outcome).toEqual({ kind: 'failed', step: 'secret:telegram', detail: 'setup-record-malformed' });
    expect(calls).toEqual([]);

    // A record of another schema version is refused too, so an older shape is never read as this one.
    writeFileSync(path, '{"schemaVersion":2,"scopes":{}}');
    expect(readSetupRecord(stateRoot, IDENTITY)).toEqual({ ok: false, reason: 'setup-record-malformed', detail: path });

    const laterCalls: string[] = [];
    const refused = await runSteps({
      stateRoot,
      identity: IDENTITY,
      scope: SCOPE,
      steps: firstSteps(laterCalls),
      now: fixedNow,
    });

    expect(refused).toEqual({ kind: 'failed', step: 'secret:telegram', detail: 'setup-record-malformed' });
    expect(laterCalls).toEqual([]);
  });

  it.each([
    '{"schemaVersion":1,"scopes":{"first-run":{}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"state":null}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"state":{"files":"x"}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"state":{"files":[{"path":1,"sha256":"a"}]}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":"job"}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":{"id":"drain"}}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":{"kind":"job"}}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":{"kind":"link"}}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":{"kind":"secret"}}}}}}',
    '{"schemaVersion":1,"scopes":{"first-run":{"steps":{"job:drain":{"state":"done","by":"setup","at":"x","detail":null,"undo":{"kind":"brew","tool":""}}}}}}',
  ])('refuses an inner shape it cannot read as malformed: %s', (text) => {
    const stateRoot = tempDir('bots-setup-');
    const path = setupFile(stateRoot, IDENTITY);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);

    expect(readSetupRecord(stateRoot, IDENTITY)).toEqual({ ok: false, reason: 'setup-record-malformed', detail: path });
  });

  it(
    'refuses with setup-busy while another setup holds the lock, and writes nothing',
    () => {
      const stateRoot = tempDir('bots-setup-');
      const lockFile = setupLockFile(stateRoot, IDENTITY);
      mkdirSync(dirname(lockFile), { recursive: true });
      writeFileSync(lockFile, JSON.stringify({ pid: process.pid, nonce: 'held', createdAt: new Date().toISOString() }));

      const written = updateSetupScope(stateRoot, IDENTITY, SCOPE, () => ({
        startedAt: 'x',
        updatedAt: 'x',
        steps: {},
      }));

      expect(written).toMatchObject({ ok: false, reason: 'setup-busy' });
      expect(existsSync(setupFile(stateRoot, IDENTITY))).toBe(false);
    },
    20_000,
  );
});
