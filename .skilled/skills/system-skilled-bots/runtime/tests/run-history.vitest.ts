// ───────────────────────────────────────────────────────────────────
// MODULE: Run History Tests
// ───────────────────────────────────────────────────────────────────
//
// The history is a read of the records already on disk, so the cases cover
// the order it answers in across identities, that an entry carries the bot,
// exit and measures its record holds, that a record which does not parse is
// named rather than dropped, and that the read creates and writes nothing.
// The verb prints that same list. A bot's own child may read it because the
// read writes nothing a run marker has to refuse.
// Every case runs in a temp state root and is removed afterwards.

import { existsSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { formatRunLine, listRunHistory } from '../lib/run-history.js';
import { writeRunRecord } from '../lib/run-record.js';
import { identityStatePaths } from '../lib/state-root.js';
import { botWorld, IDENTITY, runCli } from './runner-support.js';
import { statusWorld, writeRecord } from './status-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { RunHistoryEntry } from '../lib/run-history.js';

afterEach(cleanupTemp);

const OTHER = 'other/repo';

/** Every path under a folder, recursively, so a read that made or removed anything shows as a difference. */
function pathsUnder(folder: string): string[] {
  return readdirSync(folder, { recursive: true }).map(String).sort();
}

describe('IO-15 run records are listed newest first', () => {
  it('lists every record across identities newest first', () => {
    const world = statusWorld();
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'b', runId: 'r2', dispatchedAt: '2026-11-20T10:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    writeRecord(world.stateRoot, { identity: OTHER, botId: 'c', runId: 'r3', dispatchedAt: '2026-11-20T09:30:00.000Z', repositoryPath: '/checkouts/other-repo' });

    const history = listRunHistory(world.stateRoot);
    expect(history.entries.map((entry) => entry.runId)).toEqual(['r2', 'r3', 'r1']);
    expect(history.skipped).toEqual([]);
  });

  it('orders two runs of one instant by run id, highest first', () => {
    const world = statusWorld();
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'b', runId: 'r2', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });

    const history = listRunHistory(world.stateRoot);
    expect(history.entries.map((entry) => entry.runId)).toEqual(['r2', 'r1']);
  });

  it('keeps an unknown duration and cost null', () => {
    const world = statusWorld();
    const record = writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    const rewritten = writeRunRecord(world.stateRoot, {
      ...record,
      budget: { ...record.budget, measured: { iterations: null, elapsedMinutes: null, costUsd: null, costSource: null } },
    });
    expect(rewritten.ok).toBe(true);

    const entries = listRunHistory(world.stateRoot).entries;
    expect(entries).toHaveLength(1);
    expect(entries[0].durationMinutes).toBeNull();
    expect(entries[0].costUsd).toBeNull();
  });

  it('carries the bot, exit and measures of the record', () => {
    const world = statusWorld();
    const record = writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    const rewritten = writeRunRecord(world.stateRoot, {
      ...record,
      budget: { ...record.budget, measured: { iterations: 1, elapsedMinutes: 12.25, costUsd: 0.4567891, costSource: 'executor' } },
    });
    expect(rewritten.ok).toBe(true);

    const entries = listRunHistory(world.stateRoot).entries;
    expect(entries).toHaveLength(1);
    const entry = entries[0];
    expect(entry.botId).toBe('a');
    expect(entry.exitReason).toBe('converged');
    expect(entry.exitClass).toBeNull();
    expect(formatRunLine(entry)).toBe('2026-11-20T09:00:00.000Z\tacme/tool\ta\tr1\tconverged\tduration 12.3m\tcost $0.4568');

    const unmeasured: RunHistoryEntry = {
      identity: IDENTITY,
      botId: 'a',
      runId: 'r2',
      dispatchedAt: '2026-11-20T09:00:00.000Z',
      exitReason: 'converged',
      exitClass: null,
      durationMinutes: null,
      costUsd: null,
    };
    expect(formatRunLine(unmeasured).endsWith('\tduration -\tcost -')).toBe(true);
  });

  it('names a record that does not parse and still lists the rest', () => {
    const world = statusWorld();
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    const broken = join(identityStatePaths(world.stateRoot, IDENTITY).records, 'broken.json');
    writeFileSync(broken, 'not json');

    const history = listRunHistory(world.stateRoot);
    expect(history.skipped).toEqual([broken]);
    expect(history.entries.map((entry) => entry.runId)).toEqual(['r1']);
  });

  it('writes nothing and answers empty for a state root that is absent', () => {
    const world = statusWorld();
    writeRecord(world.stateRoot, { identity: IDENTITY, botId: 'a', runId: 'r1', dispatchedAt: '2026-11-20T09:00:00.000Z', repositoryPath: '/checkouts/acme-tool' });
    const before = pathsUnder(world.stateRoot);
    listRunHistory(world.stateRoot);
    expect(pathsUnder(world.stateRoot)).toEqual(before);

    const missing = join(tempDir('bots-history-'), 'never-made');
    expect(listRunHistory(missing)).toEqual({ entries: [], skipped: [] });
    expect(existsSync(missing)).toBe(false);
  });

  it('bots runs prints one line per record, newest first', () => {
    const world = botWorld();
    const one = runCli(world, ['run', 'manual-ok']);
    expect(one.status).toBe(0);
    const two = runCli(world, ['run', 'manual-ok']);
    expect(two.status).toBe(0);

    const listed = runCli(world, ['runs']);
    expect(listed.status).toBe(0);
    expect(listed.stderr).toBe('');
    const lines = listed.stdout.split('\n').filter((line) => line !== '');
    expect(lines).toHaveLength(2);
    for (const line of lines) {
      expect(line).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z\t/);
      expect(line).toContain(`\t${IDENTITY}\tmanual-ok\t`);
    }
    // The newest record prints first. Two runs of one instant may tie, so the first line is never earlier.
    const [firstLine, secondLine] = lines;
    expect(Date.parse(firstLine.split('\t')[0])).toBeGreaterThanOrEqual(Date.parse(secondLine.split('\t')[0]));

    const json = runCli(world, ['runs', '--json']);
    expect(json.status).toBe(0);
    const payload = JSON.parse(json.stdout) as { runs: RunHistoryEntry[]; skipped: string[] };
    expect(payload.runs).toHaveLength(2);
    expect(payload.skipped).toEqual([]);
    expect(payload.runs[0].runId).toBe(firstLine.split('\t')[3]);
  }, 120_000);

  it('bots runs names a record that does not read on stderr', () => {
    const world = botWorld();
    const ran = runCli(world, ['run', 'manual-ok']);
    expect(ran.status).toBe(0);
    // A record that does not read is named on stderr, so a short list never reads as the whole history.
    writeFileSync(join(identityStatePaths(world.stateRoot, IDENTITY).records, 'broken.json'), 'not json');

    const listed = runCli(world, ['runs']);
    expect(listed.status).toBe(0);
    expect(listed.stdout.split('\n').filter((line) => line !== '')).toHaveLength(1);
    expect(listed.stderr).toContain('broken.json did not read and was left out');
  }, 120_000);

  it('bots runs answers inside a bot run', () => {
    const world = botWorld();
    // The read writes nothing, so a run marker changes no answer it gives.
    const child = { ...world, env: { ...world.env, SKILLED_BOT_RUN_ID: 'x' } };
    const listed = runCli(child, ['runs']);
    expect(listed.status).toBe(0);
    expect(listed.stdout).toContain('bots: no runs recorded');
    expect(listed.stderr).not.toContain('child-write-refused');
  }, 120_000);
});
