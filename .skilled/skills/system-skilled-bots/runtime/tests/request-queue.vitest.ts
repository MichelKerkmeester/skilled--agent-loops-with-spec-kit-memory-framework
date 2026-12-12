// ───────────────────────────────────────────────────────────────────
// MODULE: Request Queue Tests
// ───────────────────────────────────────────────────────────────────
//
// Request queue: every move is one rename between sibling folders on one
// filesystem.

import { chmodSync, existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { afterEach, describe, expect, it } from 'vitest';

import { routeOutcome } from '../lib/request-drain.js';
import { buildRequest, eventDigest } from '../lib/request-record.js';
import {
  claimRequest,
  doneRequestsPastBound,
  enqueueRequest,
  finishRequest,
  pruneSeenMarkers,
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
import type { RunOutcome } from '../lib/runner.js';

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

  it('returns a refusal, not a throw, when the request cannot be written to tmp', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    chmodSync(folders.tmp, 0o500);
    try {
      const sent = enqueueRequest(stateRoot, request('evt-1'));
      expect(sent).toMatchObject({ ok: false, reason: 'enqueue-write-failed', detail: 'EACCES' });
    } finally {
      chmodSync(folders.tmp, 0o700);
    }
    expect(readdirSync(folders.seen)).toHaveLength(0);
    expect(readdirSync(folders.inbox)).toHaveLength(0);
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

  it('does not list a reason file when its quarantined request is gone', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const sent = request('evt-orphaned-quarantine-reason');
    const name = `${sent.id}.json`;
    const record = {
      name,
      requestId: sent.id,
      reason: 'retry-bound',
      detail: null,
      quarantinedAt: '2026-11-30T00:00:00.000Z',
    };
    writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), JSON.stringify(record));

    expect(quarantineByReason(folders)).toEqual([]);
  });

  it('removes both quarantine files when a claimed request finishes', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const sent = request('evt-finish-quarantined-request');
    const name = `${sent.id}.json`;
    const record = {
      name,
      requestId: sent.id,
      reason: 'retry-bound',
      detail: null,
      quarantinedAt: '2026-11-30T00:00:00.000Z',
    };
    writeFileSync(join(folders.claimed, name), JSON.stringify(sent));
    writeFileSync(join(folders.quarantine, name), JSON.stringify(sent));
    writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), JSON.stringify(record));

    expect(finishRequest(folders, name).ok).toBe(true);
    expect(foldersHolding(folders, name)).toEqual(['done']);
    expect(existsSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`))).toBe(false);
  });

  it('sorts the groups by reason, not by file order', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const entries = [
      { sent: request('evt-rq-a'), reason: 'paused' },
      { sent: request('evt-rq-b'), reason: 'disabled' },
      { sent: request('evt-rq-c'), reason: 'held-needs-you' },
    ];
    for (const { sent, reason } of entries) {
      const name = `${sent.id}.json`;
      const record = {
        name,
        requestId: sent.id,
        reason,
        detail: null,
        quarantinedAt: '2026-11-30T00:00:00.000Z',
      };
      writeFileSync(join(folders.quarantine, name), JSON.stringify(sent));
      writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), JSON.stringify(record));
    }
    expect(quarantineByReason(folders)).toEqual([
      { reason: 'disabled', count: 1, requestIds: [entries[1].sent.id] },
      { reason: 'held-needs-you', count: 1, requestIds: [entries[2].sent.id] },
      { reason: 'paused', count: 1, requestIds: [entries[0].sent.id] },
    ]);
  });

  it('counts a reason file that does not parse under the unreadable reason, without throwing', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const sent = request('evt-torn-quarantine-reason');
    const name = `${sent.id}.json`;
    writeFileSync(join(folders.quarantine, name), JSON.stringify(sent));
    writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), 'torn');
    expect(quarantineByReason(folders)).toEqual([
      { reason: 'reason-unreadable', count: 1, requestIds: [sent.id] },
    ]);
  });

  it('leaves out a quarantined request whose copy was queued again and is still live', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const requeued = request('evt-requeued');
    const held = request('evt-still-held');
    for (const sent of [requeued, held]) {
      const name = `${sent.id}.json`;
      writeFileSync(join(folders.quarantine, name), JSON.stringify(sent));
      writeFileSync(join(folders.quarantine, `${name}${REASON_SUFFIX}`), JSON.stringify({ name, requestId: sent.id, reason: 'paused', detail: null, quarantinedAt: '2026-11-30T00:00:00.000Z' }));
    }
    writeFileSync(join(folders.inbox, `${requeued.id}.json`), JSON.stringify(requeued));
    expect(quarantineByReason(folders)).toEqual([{ reason: 'paused', count: 1, requestIds: [held.id] }]);
  });

  it('reads a quarantine folder that does not exist as empty and leaves it absent', () => {
    const stateRoot = tempDir();
    const folders = queuePaths(stateRoot, IDENTITY);
    expect(quarantineByReason(folders)).toEqual([]);
    expect(existsSync(folders.quarantine)).toBe(false);
  });
});

describe('WF-18 seen marker prune', () => {
  const NOW = new Date('2026-12-01T00:00:00.000Z');

  /** A clock reading a whole number of days before NOW. */
  function at(daysAgo: number): Date {
    return new Date(NOW.getTime() - daysAgo * 86_400_000);
  }

  /** One request from a named source, so its source and its clock are known. */
  function sourced(source: string, eventId: string, now: Date) {
    const built = buildRequest({ workflowId: 'review', source, eventId, prompt: 'p', target: { identity: IDENTITY, path: '/tmp/x' }, now });
    if (!built.ok) throw new Error(built.reason);
    return built.value;
  }

  it('keeps an old ClickUp marker as a duplicate and removes an old Linear marker', () => {
    const stateRoot = tempDir();
    const clickup = sourced('clickup', 'wh-1:hist-1', at(40));
    const linear = sourced('linear', 'dlv-1', at(40));
    expect(enqueueRequest(stateRoot, clickup)).toMatchObject({ ok: true, value: { status: 'enqueued' } });
    expect(enqueueRequest(stateRoot, linear)).toMatchObject({ ok: true, value: { status: 'enqueued' } });
    const folders = queueFolders(stateRoot, IDENTITY);
    const linearMarker = eventDigest('review', linear.idempotencyKey);

    expect(pruneSeenMarkers(folders, { sources: ['linear'], maxAgeDays: 30, now: NOW })).toEqual({
      ok: true,
      value: { removed: [linearMarker], kept: 1 },
    });
    expect(enqueueRequest(stateRoot, clickup)).toMatchObject({ ok: true, value: { status: 'duplicate' } });
    expect(existsSync(join(folders.seen, linearMarker))).toBe(false);
  });

  it('keeps a Linear marker younger than the retention age', () => {
    const stateRoot = tempDir();
    enqueueRequest(stateRoot, sourced('linear', 'dlv-young', at(10)));
    const folders = queueFolders(stateRoot, IDENTITY);
    expect(pruneSeenMarkers(folders, { sources: ['linear'], maxAgeDays: 30, now: NOW })).toEqual({
      ok: true,
      value: { removed: [], kept: 1 },
    });
  });

  it('keeps a marker in the older one-line form', () => {
    const stateRoot = tempDir();
    const sent = request('evt-1');
    enqueueRequest(stateRoot, sent);
    const folders = queueFolders(stateRoot, IDENTITY);
    const marker = join(folders.seen, eventDigest('review', sent.idempotencyKey));
    writeFileSync(marker, `${sent.id}\n`);

    expect(pruneSeenMarkers(folders, { sources: ['webhook'], maxAgeDays: 1, now: NOW })).toEqual({
      ok: true,
      value: { removed: [], kept: 1 },
    });
    expect(existsSync(marker)).toBe(true);
  });

  it('writes the marker as one JSON object naming the request, its source and when it was seen', () => {
    const stateRoot = tempDir();
    const sent = sourced('linear', 'dlv-2', at(1));
    enqueueRequest(stateRoot, sent);
    const folders = queueFolders(stateRoot, IDENTITY);
    const text = readFileSync(join(folders.seen, eventDigest('review', sent.idempotencyKey)), 'utf8');

    expect(JSON.parse(text)).toEqual({ requestId: sent.id, source: 'linear', seenAt: sent.enqueuedAt });
  });

  it('refuses a retention age that is not a positive whole number', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);

    expect(pruneSeenMarkers(folders, { sources: ['linear'], maxAgeDays: 0, now: NOW })).toEqual({
      ok: false,
      reason: 'seen-prune-age-invalid',
    });
    expect(pruneSeenMarkers(folders, { sources: ['linear'], maxAgeDays: 1.5, now: NOW })).toEqual({
      ok: false,
      reason: 'seen-prune-age-invalid',
    });
  });
});

describe('a bound on the done folder', () => {
  /** Enqueue one request at a known time and run it to the done folder, under its request id. */
  function finished(stateRoot: string, eventId: string, now: Date): string {
    const built = buildRequest({ workflowId: 'review', source: 'webhook', eventId, target: { identity: IDENTITY, path: '/tmp/x' }, now });
    if (!built.ok) throw new Error(built.reason);
    const sent = enqueueRequest(stateRoot, built.value);
    if (!sent.ok) throw new Error(sent.reason);
    const folders = queueFolders(stateRoot, IDENTITY);
    const name = `${sent.value.requestId}.json`;
    const claimed = claimRequest(folders, name);
    if (!claimed.ok) throw new Error(claimed.reason);
    const done = finishRequest(folders, name);
    if (!done.ok) throw new Error(done.reason);
    return name;
  }

  it('lists the oldest file past the bound and deletes nothing', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    const names = ['evt-1', 'evt-2', 'evt-3'].map((eventId, index) => finished(stateRoot, eventId, new Date(Date.UTC(2026, 10, 20, 9, index))));
    expect(readdirSync(folders.done)).toHaveLength(3);

    expect(doneRequestsPastBound(folders, 2)).toEqual([names[0]]);
    expect(readdirSync(folders.done)).toHaveLength(3);
  });

  it('lists nothing for a bound at or above the file count, for a file that does not read, and for a bound that is not a positive whole number', () => {
    const stateRoot = tempDir();
    const folders = queueFolders(stateRoot, IDENTITY);
    finished(stateRoot, 'evt-1', new Date(Date.UTC(2026, 10, 20, 9, 0)));
    expect(doneRequestsPastBound(folders, 1)).toEqual([]);
    expect(doneRequestsPastBound(folders, 5)).toEqual([]);

    // A file that does not parse is never listed, so a bound can never delete data it could not read.
    finished(stateRoot, 'evt-2', new Date(Date.UTC(2026, 10, 20, 9, 1)));
    writeFileSync(join(folders.done, 'junk.json'), '{not json');
    expect(doneRequestsPastBound(folders, 2)).toEqual([]);

    expect(doneRequestsPastBound(folders, 0)).toEqual([]);
    expect(doneRequestsPastBound(folders, 1.5)).toEqual([]);
    expect(doneRequestsPastBound(folders, Number.NaN)).toEqual([]);
  });
});

describe('the runtime library imports form no cycle', () => {
  it('reaches no module again from itself through value imports', () => {
    // A type-only import is erased by the compiler, so only an import that loads a module can close a cycle.
    const lib = join(dirname(fileURLToPath(import.meta.url)), '..', 'lib');
    const edges = new Map<string, string[]>();
    for (const file of readdirSync(lib).filter((name) => name.endsWith('.ts'))) {
      const text = readFileSync(join(lib, file), 'utf8');
      const loaded = [...text.matchAll(/^(?:import|export)\s+(?!type\b)[^;]*?from\s+'\.\/([\w-]+)\.js';/gms)].map((match) => match[1] as string);
      edges.set(file.replace(/\.ts$/, ''), [...new Set(loaded)]);
    }
    expect(edges.get('request-queue')).toContain('definition');

    const cycles: string[] = [];
    const done = new Set<string>();
    const walk = (module: string, path: string[]): void => {
      if (path.includes(module)) {
        cycles.push([...path.slice(path.indexOf(module)), module].join(' -> '));
        return;
      }
      if (done.has(module)) return;
      for (const next of edges.get(module) ?? []) walk(next, [...path, module]);
      done.add(module);
    };
    for (const module of [...edges.keys()].sort()) walk(module, []);
    expect(cycles).toEqual([]);
  });
});

describe('routeOutcome', () => {
  /** One refusal the runner closed, carrying the id of the run it opened, or null when it opened none. */
  function refusal(runId: string | null): RunOutcome {
    return { kind: 'refused', cause: 'identity-unknown', detail: 'no identity', runId, recordPath: null, itemId: null };
  }

  it('stops the pass on an environment refusal only when no run was recorded, and quarantines the same refusal once a run exists', () => {
    // A refusal that carries a run id happened after that run was dispatched, so
    // stopping the pass would put its request back and dispatch it a second time;
    // only a refusal from before any run exists is a setup fault worth stopping for.
    expect(routeOutcome(refusal(null))).toEqual({ kind: 'stop', detail: 'identity-unknown: no identity' });
    expect(routeOutcome(refusal('run-1'))).toEqual({ kind: 'quarantine', reason: 'identity-unknown', detail: 'no identity' });
  });
});
