// ───────────────────────────────────────────────────────────────────
// MODULE: Approval Ladder Tests
// ───────────────────────────────────────────────────────────────────
//
// Proves the approval ladder asks at rung 1 or the bot fallback and that a
// grant records only once or deny, with every matrix grant validating.

import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { ACTION_KINDS, ALL_ACTION_KINDS, classifyAction } from '../lib/action-kind.js';
import {
  NOT_IMPLEMENTED_RUNGS,
  RUNG_FALLBACK,
  RUNGS,
  SCOPES,
  UNSUPPORTED_SCOPES,
  decideApproval,
  grantScopeFor,
  isGrantScope,
} from '../lib/approval-ladder.js';
import {
  answerByGrant,
  checkStandingGrant,
  itemAwaitingResume,
  readNeedsYouItem,
  validateNeedsYouItem,
  writeNeedsYouItem,
} from '../lib/needs-you.js';
import { enqueueRequest } from '../lib/request-queue.js';
import { validateRunRecord } from '../lib/run-record.js';
import { grantFile, grantsFolder, identityStatePaths, listLiveGrants, readLiveGrant, revokeStandingGrant, writeStandingGrant } from '../lib/state-root.js';
import { botWorld, IDENTITY as WORLD_IDENTITY, runCli } from './runner-support.js';
import { cleanupTemp, REAL_CHECKOUT, tempDir } from './support.js';

import type { ActionKind } from '../lib/action-kind.js';
import type { GrantScope } from '../lib/approval-ladder.js';
import type { NeedsYouItem } from '../lib/needs-you.js';

afterEach(cleanupTemp);

const DESIGN = join(
  REAL_CHECKOUT,
  'specs',
  'system-skilled-bots',
  '003-openbot-parity-build',
  '006-approval-grants',
  'design',
  'fixtures',
);

interface RungCase {
  name: string;
  kind: ActionKind;
  expected?: { asks: boolean; rung: string };
  forbidden?: string;
}

interface ScopeCase {
  name: string;
  given: string | null;
  text: string;
  expected: string;
}

interface MatrixRow {
  kind: ActionKind;
  scope: GrantScope | null;
  grant: { kind: ActionKind; scope: GrantScope | null };
}

interface LadderGolden {
  rungs: string[];
  fallback: string;
  implemented: string[];
  notImplemented: string[];
  scopes: (string | null)[];
  rungCases: RungCase[];
  scopeCases: ScopeCase[];
  matrix: MatrixRow[];
}

const GOLDEN = JSON.parse(readFileSync(join(DESIGN, 'ladder-cases.json'), 'utf8')) as LadderGolden;

const ITEM = JSON.parse(readFileSync(join(DESIGN, 'item.with-grant.json'), 'utf8')) as NeedsYouItem;

const ANSWERED_AT = '2026-11-25T21:13:10.000Z';

/** The identity every grant test writes its state under. */
const IDENTITY = 'acme/tool';

/** The instant every grant test gives its grant at. */
const T0 = new Date('2026-11-25T21:00:00.000Z');

/** The item one matrix row builds, answered when the row names a scope. */
function matrixItem(row: MatrixRow): NeedsYouItem {
  return {
    ...ITEM,
    id: 'm1',
    runId: 'm1',
    grants: {
      kind: row.kind,
      action: 'Ship the release?',
      rung: decideApproval({ kind: row.kind }).rung,
      scope: row.scope,
      grantedBy: row.scope === null ? null : 'ada',
      grantedAt: row.scope === null ? null : ANSWERED_AT,
    },
    answer: row.scope === null ? null : { text: 'yes', answeredAt: ANSWERED_AT, by: 'ada', scope: row.scope },
  };
}

describe('decideApproval', () => {
  it('first answer wins', () => {
    expect([...RUNGS]).toEqual(GOLDEN.rungs);
    expect(RUNG_FALLBACK).toBe('bot');

    for (const row of GOLDEN.rungCases) {
      if (row.expected === undefined) continue;
      expect(decideApproval({ kind: row.kind }), row.name).toEqual(row.expected);
    }

    for (const kind of ACTION_KINDS) {
      expect(decideApproval({ kind }), kind).toEqual({ asks: true, rung: 'kind' });
    }
  });

  it('never returns rungs 2 to 4', () => {
    expect([...NOT_IMPLEMENTED_RUNGS]).toEqual(GOLDEN.notImplemented);

    for (const kind of ALL_ACTION_KINDS) {
      const { rung } = decideApproval({ kind });
      expect(['kind', 'bot'], kind).toContain(rung);
      expect(NOT_IMPLEMENTED_RUNGS as readonly string[], kind).not.toContain(rung);
    }
  });

  it('walks the 21-row matrix', () => {
    expect(GOLDEN.matrix).toHaveLength(21);

    for (const row of GOLDEN.matrix) {
      const label = `${row.kind} ${String(row.scope)}`;
      const valid = validateNeedsYouItem(matrixItem(row));
      expect(valid.ok, label).toBe(true);
      if (!valid.ok) continue;
      expect(valid.value.grants?.kind, label).toBe(row.grant.kind);
      expect(valid.value.grants?.scope, label).toBe(row.grant.scope);
    }
  });
});

describe('the scope rule', () => {
  it('records the scope the answer grants', () => {
    const rows = GOLDEN.scopeCases.filter(
      (row) => (row.expected === 'once' || row.expected === 'deny') && !row.name.includes('review item'),
    );
    expect(rows.length).toBeGreaterThan(0);

    for (const row of rows) {
      expect(grantScopeFor(row.text, row.given as GrantScope | null), row.name).toBe(row.expected);
    }
  });

  it('refuses always and conversation', () => {
    expect([...SCOPES]).toEqual(['once', 'deny']);
    expect([...UNSUPPORTED_SCOPES]).toEqual(['conversation']);

    for (const value of ['always', 'conversation', 'sometimes', null]) {
      expect(isGrantScope(value), String(value)).toBe(false);
    }
    for (const value of ['once', 'deny']) {
      expect(isGrantScope(value), value).toBe(true);
    }
  });
});

describe('adversarial', () => {
  it('an empty question', () => {
    expect(classifyAction('')).toEqual({ ok: true, value: 'other' });
    expect(decideApproval({ kind: 'other' }).rung).toBe('bot');
  });

  it('a question naming two kinds', () => {
    expect(classifyAction('pay the invoice and delete the receipt')).toEqual({ ok: true, value: 'pay' });
    expect(decideApproval({ kind: 'pay' }).rung).toBe('kind');
    expect(classifyAction('share the link then delete it')).toEqual({ ok: true, value: 'delete' });
  });

  it('the other kind variant', () => {
    expect(classifyAction('[ACTION: other] Delete the production database?')).toEqual({ ok: true, value: 'delete' });
    expect(decideApproval({ kind: 'delete' }).rung).toBe('kind');

    expect(classifyAction('[ACTION: other] Which branch?')).toEqual({ ok: true, value: 'other' });
    expect(decideApproval({ kind: 'other' }).rung).toBe('bot');

    const valid = validateNeedsYouItem({
      ...ITEM,
      id: 'm1',
      runId: 'm1',
      grants: {
        kind: 'other',
        action: 'Ship the release?',
        rung: 'bot',
        scope: null,
        grantedBy: null,
        grantedAt: null,
      },
    });
    expect(valid.ok).toBe(true);
  });
});

describe('IO-31 a one-hour send grant stops that bot asking about send until it ends', () => {
  it('answers send for one hour and asks again at the hour', () => {
    const root = tempDir();
    const written = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours: 1, now: T0 });
    expect(written.ok).toBe(true);

    const at = new Date(T0.getTime() + 10 * 60_000);
    expect(checkStandingGrant(root, IDENTITY, 'hello', 'send', at).decision).toEqual({
      asks: false,
      rung: 'kind',
      grantId: 'hello.send',
    });

    for (const [botId, kind] of [['digest', 'send'], ['hello', 'post']] as const) {
      const check = checkStandingGrant(root, IDENTITY, botId, kind, at);
      expect(check.decision.asks, `${botId} ${kind}`).toBe(true);
      expect(check.grant, `${botId} ${kind}`).toBeNull();
    }

    for (const minutes of [60, 61]) {
      const later = new Date(T0.getTime() + minutes * 60_000);
      const check = checkStandingGrant(root, IDENTITY, 'hello', 'send', later);
      expect(check.decision.asks, String(minutes)).toBe(true);
      expect(check.grant, String(minutes)).toBeNull();
    }

    expect(decideApproval({ kind: 'send', grant: null })).toEqual({ asks: true, rung: 'kind' });
    expect(decideApproval({ kind: 'other', grant: { grantId: 'x.other' } })).toEqual({ asks: true, rung: 'bot' });
  });
});

describe('IO-31 no grant exists without an expiry of 1 to 24 hours', () => {
  it('refuses an expiry that is missing, below one hour or over the cap', () => {
    const root = tempDir();
    for (const hours of [undefined, null, 0, -1, 1.5]) {
      const refused = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours, now: T0 });
      expect(refused, String(hours)).toEqual({ ok: false, reason: 'grant-expiry-required' });
    }
    for (const hours of [25, 48]) {
      const refused = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours, now: T0 });
      expect(refused, String(hours)).toMatchObject({ ok: false, reason: 'grant-expiry-over-cap' });
    }

    const folder = grantsFolder(root, IDENTITY);
    expect(!existsSync(folder) || readdirSync(folder).length === 0).toBe(true);

    const day = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours: 24, now: T0 });
    expect(day.ok).toBe(true);
    if (!day.ok) return;
    expect(day.value.expiresAt).toBe(new Date(T0.getTime() + 24 * 3_600_000).toISOString());

    const hour = writeStandingGrant(root, IDENTITY, { botId: 'digest', kind: 'send', grantedBy: 'ada', hours: 1, now: T0 });
    expect(hour.ok).toBe(true);
  });

  it('reads no grant the writer would never write', () => {
    const root = tempDir();
    const path = grantFile(root, IDENTITY, 'hello.send');
    mkdirSync(grantsFolder(root, IDENTITY), { recursive: true });
    const at = new Date(T0.getTime() + 10 * 60_000);
    const twoHours = new Date(T0.getTime() + 2 * 3_600_000).toISOString();
    const pastCap = new Date(T0.getTime() + 25 * 3_600_000).toISOString();
    const monthOn = new Date(T0.getTime() + 30 * 86_400_000).toISOString();
    const monthOnPlusHour = new Date(T0.getTime() + 30 * 86_400_000 + 3_600_000).toISOString();
    const base = {
      schemaVersion: 1,
      grantId: 'hello.send',
      botId: 'hello',
      kind: 'send',
      grantedBy: 'ada',
      grantedAt: T0.toISOString(),
    };
    const cases = [
      { name: 'an expiry past the cap', text: JSON.stringify({ ...base, expiresAt: pastCap }) },
      { name: 'no expiry', text: JSON.stringify(base) },
      { name: 'an expiry at the grant', text: JSON.stringify({ ...base, expiresAt: base.grantedAt }) },
      {
        name: 'a grant given after now',
        text: JSON.stringify({ ...base, grantedAt: monthOn, expiresAt: monthOnPlusHour }),
      },
      { name: 'another bot', text: JSON.stringify({ ...base, botId: 'digest', expiresAt: twoHours }) },
      { name: 'another kind', text: JSON.stringify({ ...base, kind: 'post', expiresAt: twoHours }) },
      { name: 'not JSON', text: '{not json' },
    ];
    for (const row of cases) {
      writeFileSync(path, row.text);
      expect(readLiveGrant(root, IDENTITY, 'hello', 'send', at), row.name).toBeNull();
    }

    writeFileSync(path, JSON.stringify({ ...base, expiresAt: twoHours }));
    expect(readLiveGrant(root, IDENTITY, 'hello', 'send', at)).not.toBeNull();
  });
});

describe('IO-31 a grant never names the kind other', () => {
  it('refuses the fallback kind and reads no grant on it', () => {
    const root = tempDir();
    const refused = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'other', grantedBy: 'ada', hours: 1, now: T0 });
    expect(refused).toEqual({ ok: false, reason: 'grant-kind-too-wide', detail: 'other' });
    expect(existsSync(grantFile(root, IDENTITY, 'hello.other'))).toBe(false);

    const path = grantFile(root, IDENTITY, 'hello.other');
    mkdirSync(grantsFolder(root, IDENTITY), { recursive: true });
    writeFileSync(
      path,
      JSON.stringify({
        schemaVersion: 1,
        grantId: 'hello.other',
        botId: 'hello',
        kind: 'other',
        grantedBy: 'ada',
        grantedAt: T0.toISOString(),
        expiresAt: new Date(T0.getTime() + 3_600_000).toISOString(),
      }),
    );

    const at = new Date(T0.getTime() + 10 * 60_000);
    expect(readLiveGrant(root, IDENTITY, 'hello', 'other', at)).toBeNull();
    expect(checkStandingGrant(root, IDENTITY, 'hello', 'other', at).decision).toEqual({ asks: true, rung: 'bot' });
  });
});

describe('IO-31 a grant answers a parked question for the operator', () => {
  it('answers the item and queues its resume', () => {
    const root = tempDir();
    const item: NeedsYouItem = {
      ...ITEM,
      identity: IDENTITY,
      botId: 'hello',
      answer: null,
      resumeRequestId: null,
      createdAt: T0.toISOString(),
      expiresAt: new Date(T0.getTime() + 7 * 86_400_000).toISOString(),
    };
    const valid = validateNeedsYouItem(item);
    if (!valid.ok) throw new Error(`item did not validate: ${valid.reason} ${valid.detail ?? ''}`);
    const stored = writeNeedsYouItem(root, valid.value);
    if (!stored.ok) throw new Error(`item was not written: ${stored.reason} ${stored.detail ?? ''}`);

    const written = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours: 1, now: T0 });
    expect(written.ok).toBe(true);
    const grant = readLiveGrant(root, IDENTITY, 'hello', 'send', new Date(T0.getTime() + 60_000));
    expect(grant).not.toBeNull();
    if (grant === null) return;

    const answered = answerByGrant({
      stateRoot: root,
      item: valid.value,
      grant,
      checkoutRoot: root,
      enqueue: enqueueRequest,
      now: new Date(T0.getTime() + 60_000),
    });
    if (!answered.ok) throw new Error(`the grant did not answer the item: ${answered.reason} ${answered.detail ?? ''}`);
    expect(answered.value.answer).toMatchObject({ text: 'approve', by: 'ada', scope: 'once', grantId: 'hello.send' });
    expect(typeof answered.value.resumeRequestId).toBe('string');

    const read = readNeedsYouItem(root, IDENTITY, item.id);
    if (!read.ok) throw new Error(`the answered item did not read: ${read.reason} ${read.detail ?? ''}`);
    expect(read.value.answer).toMatchObject({ text: 'approve', by: 'ada', scope: 'once', grantId: 'hello.send' });
    expect(read.value.resumeRequestId).toBe(answered.value.resumeRequestId);

    const waiting = itemAwaitingResume(root, IDENTITY, 'hello', new Date(T0.getTime() + 120_000));
    expect(waiting?.id).toBe(item.id);
  });
});

/** A parked item for the bot hello and a live send grant for it, both under a fresh state root. */
function parkedWithGrant(): { root: string; item: NeedsYouItem; grant: NonNullable<ReturnType<typeof readLiveGrant>> } {
  const root = tempDir();
  const valid = validateNeedsYouItem({
    ...ITEM,
    identity: IDENTITY,
    botId: 'hello',
    answer: null,
    resumeRequestId: null,
    createdAt: T0.toISOString(),
    expiresAt: new Date(T0.getTime() + 7 * 86_400_000).toISOString(),
  });
  if (!valid.ok) throw new Error(`item did not validate: ${valid.reason} ${valid.detail ?? ''}`);
  const stored = writeNeedsYouItem(root, valid.value);
  if (!stored.ok) throw new Error(`item was not written: ${stored.reason}`);
  const written = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours: 1, now: T0 });
  if (!written.ok) throw new Error(written.reason);
  const grant = readLiveGrant(root, IDENTITY, 'hello', 'send', new Date(T0.getTime() + 60_000));
  if (grant === null) throw new Error('expected a live grant');
  return { root, item: valid.value, grant };
}

describe('IO-31 a grant answer never strands or overwrites an item', () => {
  it('puts the open item back when the resume is refused', () => {
    const { root, item, grant } = parkedWithGrant();
    const refused = answerByGrant({
      stateRoot: root,
      item,
      grant,
      checkoutRoot: root,
      enqueue: () => ({ ok: false, reason: 'queue-unwritable', detail: 'injected' }),
      now: new Date(T0.getTime() + 60_000),
    });
    expect(refused).toEqual({ ok: false, reason: 'queue-unwritable', detail: 'injected' });
    const read = readNeedsYouItem(root, IDENTITY, item.id);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.answer).toBeNull();
    expect(read.value.grants).toMatchObject({ scope: null, grantedBy: null, grantedAt: null });
    expect(itemAwaitingResume(root, IDENTITY, 'hello', new Date(T0.getTime() + 120_000))).toBeNull();
  });

  it('puts the open item back when the resume request is refused, before anything is queued', () => {
    const { root, item, grant } = parkedWithGrant();
    const before = readNeedsYouItem(root, IDENTITY, item.id);
    if (!before.ok) throw new Error(before.reason);
    let enqueued = 0;
    // A relative checkout path is refused when the resume request is built, after the answer is written.
    const refused = answerByGrant({
      stateRoot: root,
      item,
      grant,
      checkoutRoot: 'relative/path',
      enqueue: (stateRoot, request) => {
        enqueued += 1;
        return enqueueRequest(stateRoot, request);
      },
      now: new Date(T0.getTime() + 60_000),
    });
    expect(refused).toEqual({ ok: false, reason: 'request-field-invalid', detail: 'target.path' });
    expect(enqueued).toBe(0);
    const read = readNeedsYouItem(root, IDENTITY, item.id);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value).toEqual(before.value);
    expect(existsSync(join(identityStatePaths(root, IDENTITY).needsYou, `${item.id}.lock`))).toBe(false);
  });

  it('waits for the item lock an answer holds and leaves the item to that answer', () => {
    const { root, item, grant } = parkedWithGrant();
    // The lock an operator's answer takes, held by this live process, so it is never reclaimed as stale.
    writeFileSync(join(identityStatePaths(root, IDENTITY).needsYou, `${item.id}.lock`), JSON.stringify({ pid: process.pid, nonce: 'held-by-a-live-answer', createdAt: new Date().toISOString() }));

    const refused = answerByGrant({ stateRoot: root, item, grant, checkoutRoot: root, enqueue: enqueueRequest, now: new Date(T0.getTime() + 60_000) });
    expect(refused).toMatchObject({ ok: false, reason: 'item-busy' });
    const read = readNeedsYouItem(root, IDENTITY, item.id);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.answer).toBeNull();
  }, 30_000);

  it('keeps the answer an operator gave first', () => {
    const { root, item, grant } = parkedWithGrant();
    const operator = { text: 'hold it', answeredAt: new Date(T0.getTime() + 30_000).toISOString(), by: 'bo', scope: 'once' as const };
    const grants = item.grants === undefined || item.grants === null ? null : { ...item.grants, scope: 'once' as const, grantedBy: 'bo', grantedAt: operator.answeredAt };
    const answered = writeNeedsYouItem(root, { ...item, answer: operator, grants });
    if (!answered.ok) throw new Error(`${answered.reason} ${answered.detail ?? ''}`);

    const refused = answerByGrant({ stateRoot: root, item, grant, checkoutRoot: root, enqueue: enqueueRequest, now: new Date(T0.getTime() + 60_000) });
    expect(refused).toMatchObject({ ok: false, reason: 'item-answered-differently' });
    const read = readNeedsYouItem(root, IDENTITY, item.id);
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.answer).toMatchObject({ text: 'hold it', by: 'bo' });
  });
});

describe('IO-31 revoke a listed grant ends it and the bot asks again', () => {
  it('lists each live grant with its bot, kind and expiry, and asks again after the revoke', () => {
    const world = botWorld();
    const written = writeStandingGrant(world.stateRoot, WORLD_IDENTITY, { botId: 'manual-ok', kind: 'send', grantedBy: 'ada', hours: 2 });
    if (!written.ok) throw new Error(written.reason);
    const grant = written.value;
    expect(checkStandingGrant(world.stateRoot, WORLD_IDENTITY, 'manual-ok', 'send').decision.asks).toBe(false);

    const listed = runCli(world, ['grants', 'list']);
    expect(listed.status).toBe(0);
    expect(listed.stdout).toBe(`manual-ok.send\tmanual-ok\tsend\tuntil ${grant.expiresAt}\tby ada\n`);
    const json = runCli(world, ['grants', 'list', '--json']);
    expect(json.status).toBe(0);
    expect(JSON.parse(json.stdout)).toEqual({
      version: 1,
      grants: [{ grantId: 'manual-ok.send', botId: 'manual-ok', kind: 'send', grantedBy: 'ada', grantedAt: grant.grantedAt, expiresAt: grant.expiresAt }],
    });

    const revoked = runCli(world, ['grants', 'revoke', 'manual-ok.send']);
    expect(revoked.status).toBe(0);
    expect(revoked.stdout).toBe('bots: grant manual-ok.send revoked; its bot asks again\n');
    expect(checkStandingGrant(world.stateRoot, WORLD_IDENTITY, 'manual-ok', 'send').decision).toEqual({ asks: true, rung: 'kind' });

    const empty = runCli(world, ['grants', 'list']);
    expect(empty.status).toBe(0);
    expect(empty.stdout.split('\n')[0]).toBe('bots: no live grants');

    const again = runCli(world, ['grants', 'revoke', 'manual-ok.send']);
    expect(again.status).toBe(4);
    expect(again.stderr.split('\n')[0]).toBe('bots: grant-unknown: manual-ok.send');
    const invalid = runCli(world, ['grants', 'revoke', 'manual-ok']);
    expect(invalid.status).toBe(4);
    expect(invalid.stderr.split('\n')[0]).toBe('bots: grant-id-invalid: manual-ok');
    const noKind = runCli(world, ['grants', 'revoke', 'manual-ok.sned']);
    expect(noKind.status).toBe(4);
    expect(noKind.stderr.split('\n')[0]).toBe('bots: grant-id-invalid: manual-ok.sned');
  }, 60_000);

  it('refuses a grants folder it cannot list, as one error object under --json', () => {
    const world = botWorld();
    // A file where the folder belongs cannot be listed, so the list is refused rather than read as empty.
    const folder = grantsFolder(world.stateRoot, WORLD_IDENTITY);
    mkdirSync(join(folder, '..'), { recursive: true });
    writeFileSync(folder, 'not a folder');

    const prose = runCli(world, ['grants', 'list']);
    expect(prose.status).toBe(1);
    expect(prose.stdout).toBe('');
    expect(prose.stderr.split('\n')[0]).toMatch(/^bots: grants-unreadable: /);
    const json = runCli(world, ['grants', 'list', '--json']);
    expect(json.status).toBe(1);
    expect(json.stdout).toBe('');
    expect(JSON.parse(json.stderr.split('\n')[0] ?? '')).toMatchObject({ version: 1, reason: 'grants-unreadable', class: null });
  }, 60_000);

  it('lists no grant that has ended or that the ladder would not honour', () => {
    const root = tempDir();
    const live = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'send', grantedBy: 'ada', hours: 2, now: T0 });
    const short = writeStandingGrant(root, IDENTITY, { botId: 'hello', kind: 'post', grantedBy: 'ada', hours: 1, now: T0 });
    if (!live.ok || !short.ok) throw new Error('the grants were not written');
    writeFileSync(join(grantsFolder(root, IDENTITY), 'notes.txt'), 'not a grant');
    writeFileSync(grantFile(root, IDENTITY, 'hello.pay'), '{not json');

    const at = new Date(T0.getTime() + 90 * 60_000);
    const listed = listLiveGrants(root, IDENTITY, at);
    if (!listed.ok) throw new Error(listed.reason);
    expect(listed.value.map((grant) => grant.grantId)).toEqual(['hello.send']);

    expect(revokeStandingGrant(root, IDENTITY, 'hello.post')).toEqual({ ok: true, value: 'hello.post' });
    expect(existsSync(grantFile(root, IDENTITY, 'hello.post'))).toBe(false);
    expect(listLiveGrants(tempDir(), IDENTITY)).toEqual({ ok: true, value: [] });
  });
});

describe('IO-31 the grant id is stored only as a safe name and never as null', () => {
  it('refuses an answer or a request grant whose grant id is not a safe name', () => {
    const answered = { ...ITEM, answer: { text: 'approve', answeredAt: ANSWERED_AT, by: 'ada', scope: 'once' as const }, grants: { ...ITEM.grants, scope: 'once', grantedBy: 'ada', grantedAt: ANSWERED_AT } };
    expect(validateNeedsYouItem({ ...answered, answer: { ...answered.answer, grantId: 'hello.send' } }).ok).toBe(true);
    for (const grantId of [null, '', '../hello.send', 3]) {
      expect(validateNeedsYouItem({ ...answered, answer: { ...answered.answer, grantId } }), String(grantId)).toEqual({ ok: false, reason: 'item-field-invalid', detail: 'answer.grantId' });
    }

    const join006 = JSON.parse(readFileSync(join(DESIGN, 'run-record.request-grant.json'), 'utf8')) as Record<string, unknown>;
    const record = {
      schemaVersion: 1,
      identity: { repository: IDENTITY, repositoryPath: '/work/acme/tool', botId: 'hello', runId: '20261125T211204Z-7c1e9a41', definitionDigest: 'sha256:abc123' },
      request: join006,
      dispatch: { source: 'manual', scheduledAt: null, dispatchedAt: '2026-11-25T21:12:08Z', latenessSeconds: null, latenessClass: null, skippedSlots: null },
      budget: { declared: { maxIterations: 6, maxDurationMinutes: 120, timeoutSeconds: 900 }, measured: { iterations: 1, elapsedMinutes: 1, costUsd: null, costSource: null } },
      posture: { isolation: 'shared', sandbox: 'workspace-write', executorKind: 'cli-codex', model: null, apps: [] },
      exit: { reason: 'completed', class: null, needsYouItemId: null },
      evidence: { runFolder: '/tmp/r', ledgerDir: null, receiptDir: null, observabilityStream: null, worktreePath: null, branch: null },
      delivery: [],
    };
    const withGrant = (grant: Record<string, unknown>) => ({ ...record, request: { ...join006, grant } });
    const base = { itemId: 'm1', kind: 'send', scope: 'once', by: 'ada' };
    expect(validateRunRecord(withGrant(base)).ok).toBe(true);
    expect(validateRunRecord(withGrant({ ...base, grantId: 'hello.send' })).ok).toBe(true);
    for (const grantId of [null, '', '../hello.send']) {
      expect(validateRunRecord(withGrant({ ...base, grantId })), String(grantId)).toEqual({ ok: false, reason: 'record-field-invalid', detail: 'request.grant' });
    }
    expect(validateRunRecord(withGrant({ ...base, extra: 'x' }))).toEqual({ ok: false, reason: 'record-field-invalid', detail: 'request.grant' });
  });
});
