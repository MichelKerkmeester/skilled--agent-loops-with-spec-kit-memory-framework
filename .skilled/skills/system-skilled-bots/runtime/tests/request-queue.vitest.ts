// ───────────────────────────────────────────────────────────────────
// MODULE: Request Queue Tests
// ───────────────────────────────────────────────────────────────────
//
// Request queue: every move is one rename between sibling folders on one
// filesystem.

import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { buildRequest } from '../lib/request-record.js';
import {
  claimRequest,
  enqueueRequest,
  finishRequest,
  queueFolders,
  quarantineByReason,
  quarantineRequest,
  queuePaths,
  readClaimed,
  readQuarantineReasons,
  retryRequest,
} from '../lib/request-queue.js';
import { REQUEST_FOLDERS } from '../lib/state-root.js';
import { cleanupTemp, tempDir } from './support.js';

afterEach(cleanupTemp);

const IDENTITY = 'acme/tool';

function request(eventId: string, prompt = 'p') {
  const built = buildRequest({ workflowId: 'review', source: 'webhook', eventId, prompt, target: { identity: IDENTITY, path: '/tmp/x' } });
  if (!built.ok) throw new Error(built.reason);
  return built.value;
}

/** The folders that hold a file of this name. */
function foldersHolding(folders: ReturnType<typeof queueFolders>, name: string): string[] {
  return REQUEST_FOLDERS.filter((folder) => existsSync(join(folders[folder], name)));
}

describe('request queue', () => {
  it('puts every folder on one device and leaves only the finished request in the watched folder', () => {
    const stateRoot = tempDir();
    const sent = enqueueRequest(stateRoot, request('evt-1'));
    expect(sent).toMatchObject({ ok: true, value: { status: 'enqueued' } });
    const folders = queueFolders(stateRoot, IDENTITY);
    const devices = new Set(REQUEST_FOLDERS.map((folder) => statSync(folders[folder]).dev));
    expect(devices.size).toBe(1);
    expect(readdirSync(folders.inbox)).toHaveLength(1);
    expect(readdirSync(folders.tmp)).toHaveLength(0);
    expect(readdirSync(folders.seen)).toHaveLength(1);
  });

  it('reports a re-sent event as a duplicate and writes nothing more', () => {
    const stateRoot = tempDir();
    enqueueRequest(stateRoot, request('evt-1', 'first'));
    const again = enqueueRequest(stateRoot, request('evt-1', 'changed'));
    expect(again).toMatchObject({ ok: true, value: { status: 'duplicate', path: null } });
    const folders = queueFolders(stateRoot, IDENTITY);
    expect(readdirSync(folders.inbox)).toHaveLength(1);
    expect(readdirSync(folders.tmp)).toHaveLength(0);
  });

  it('lets only one claim win and keeps a request in exactly one folder after each move', () => {
    const stateRoot = tempDir();
    const sent = request('evt-1');
    enqueueRequest(stateRoot, sent);
    const folders = queueFolders(stateRoot, IDENTITY);
    const name = `${sent.id}.json`;

    expect(claimRequest(folders, name).ok).toBe(true);
    expect(claimRequest(folders, name)).toMatchObject({ ok: false, reason: 'claim-lost' });
    expect(foldersHolding(folders, name)).toEqual(['claimed']);

    expect(retryRequest(folders, name, sent).ok).toBe(true);
    expect(foldersHolding(folders, name)).toEqual(['inbox']);
    claimRequest(folders, name);
    expect(readClaimed(folders, name)).toMatchObject({ ok: true, value: { attempts: 1 } });

    expect(quarantineRequest(folders, name, sent.id, 'disabled', null).ok).toBe(true);
    expect(foldersHolding(folders, name)).toEqual(['quarantine']);
    expect(readQuarantineReasons(folders)).toMatchObject([{ requestId: sent.id, reason: 'disabled' }]);
    expect(finishRequest(folders, name)).toMatchObject({ ok: false, reason: 'request-vanished' });
  });

  it('reads a file that is not a request as a refusal, never as a request', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    writeFileSync(join(folders.claimed, 'junk.json'), '{not json');
    expect(readClaimed(folders, 'junk.json')).toMatchObject({ ok: false, reason: 'request-invalid' });
    expect(readFileSync(join(folders.claimed, 'junk.json'), 'utf8')).toBe('{not json');
  });
});

describe('WF-11 quarantined requests are grouped by reason', () => {
  /** The suffix a reason file carries, beside the quarantined entry of the same name. */
  const REASON_SUFFIX = '.reason.json';

  /** Enqueue one request, claim it, then quarantine it under one reason. */
  function quarantineOne(stateRoot: string, eventId: string, reason: string): string {
    const folders = queueFolders(stateRoot, IDENTITY);
    const sent = request(eventId);
    enqueueRequest(stateRoot, sent);
    const name = `${sent.id}.json`;
    claimRequest(folders, name);
    quarantineRequest(folders, name, sent.id, reason, null);
    return sent.id;
  }

  it('groups the requests by reason and sorts each group', () => {
    const stateRoot = tempDir();
    const pausedA = quarantineOne(stateRoot, 'evt-paused-a', 'paused');
    const pausedB = quarantineOne(stateRoot, 'evt-paused-b', 'paused');
    const disabled = quarantineOne(stateRoot, 'evt-disabled', 'disabled');
    const folders = queueFolders(stateRoot, IDENTITY);
    expect(quarantineByReason(folders)).toEqual([
      { reason: 'disabled', count: 1, requestIds: [disabled] },
      { reason: 'paused', count: 2, requestIds: [pausedA, pausedB].sort() },
    ]);
  });

  it('sorts the groups by reason, not by file order', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const entries = [
      { name: 'rq-a.json', requestId: 'rq-a', reason: 'paused' },
      { name: 'rq-b.json', requestId: 'rq-b', reason: 'disabled' },
      { name: 'rq-c.json', requestId: 'rq-c', reason: 'held-needs-you' },
    ];
    for (const { name, requestId, reason } of entries) {
      const record = { name, requestId, reason, detail: null, quarantinedAt: '2026-11-30T00:00:00.000Z' };
      writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), JSON.stringify(record));
    }
    expect(quarantineByReason(folders)).toEqual([
      { reason: 'disabled', count: 1, requestIds: ['rq-b'] },
      { reason: 'held-needs-you', count: 1, requestIds: ['rq-c'] },
      { reason: 'paused', count: 1, requestIds: ['rq-a'] },
    ]);
  });

  it('counts a reason file that does not parse under the unreadable reason, without throwing', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    writeFileSync(join(folders.quarantine, `rq-torn.json${REASON_SUFFIX}`), 'torn');
    expect(quarantineByReason(folders)).toEqual([{ reason: 'reason-unreadable', count: 1, requestIds: ['rq-torn'] }]);
  });

  it('reads a quarantine folder that does not exist as empty and leaves it absent', () => {
    const stateRoot = tempDir();
    const folders = queuePaths(stateRoot, IDENTITY);
    expect(quarantineByReason(folders)).toEqual([]);
    expect(existsSync(folders.quarantine)).toBe(false);
  });
});
