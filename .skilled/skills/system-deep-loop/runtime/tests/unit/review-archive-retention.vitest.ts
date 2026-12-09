// ───────────────────────────────────────────────────────────────────
// MODULE: Review Archive Retention
// ───────────────────────────────────────────────────────────────────

// Every restart archives the whole review packet, and in the audited run 26
// archives reached 8.8 GB, mostly pre-dispatch containment baselines and
// executor session folders. Retention keeps the newest archive whole, because a
// refused re-review moves it back, and strips only that bulk from older ones.

import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

const SCRIPT = resolve(__dirname, '../../scripts/review-archive-retention.cjs');

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function put(path: string, content = 'x'.repeat(1024)) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

// One archived generation: a fan-out root with one lineage, plus the bulk.
function archive(root: string, slug: string): string {
  const dir = join(root, slug);
  put(join(dir, 'review-report.md'), '# report');
  put(join(dir, 'deep-review-findings-registry.json'), '{}');
  put(join(dir, 'rereview-state.json'), '{}');
  const lineage = join(dir, 'lineages', 'vibe-1');
  put(join(lineage, 'deep-review-state.jsonl'), '{}\n');
  put(join(lineage, 'iterations', 'iteration-001.md'), 'it');
  put(join(lineage, 'logs', 'fanout-lineage.out'), 'log');
  put(join(lineage, 'containment', 'quarantine', 'pass-1', 'a.txt'), 'evidence');
  put(join(lineage, 'containment', 'baseline', 'src', 'big.txt'));
  put(join(lineage, 'vibe-home', 'logs', 'session.jsonl'));
  put(join(lineage, 'vibe-output', 'session', 'journal.jsonl'));
  return dir;
}

function run(args: string[]) {
  return spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8' });
}

describe('review archive retention', () => {
  it('keeps the newest archive whole and strips only the bulk from older ones', () => {
    const root = mkdtempSync(join(tmpdir(), 'retention-'));
    dirs.push(root);
    const oldest = archive(root, '20261207T010000Z');
    const middle = archive(root, '20261208T010000Z');
    const newest = archive(root, '20261209T010000Z');

    const result = run(['--archive-root', root]);
    expect(result.status).toBe(0);
    const summary = JSON.parse(result.stdout);
    expect(summary.kept).toEqual(['20261209T010000Z']);
    expect(summary.pruned.map((entry: { archive: string }) => entry.archive)).toEqual(['20261207T010000Z', '20261208T010000Z']);

    for (const dir of [oldest, middle]) {
      const lineage = join(dir, 'lineages', 'vibe-1');
      expect(existsSync(join(lineage, 'containment', 'baseline'))).toBe(false);
      expect(existsSync(join(lineage, 'vibe-home'))).toBe(false);
      expect(existsSync(join(lineage, 'vibe-output'))).toBe(false);
      expect(existsSync(join(lineage, 'containment', 'quarantine', 'pass-1', 'a.txt'))).toBe(true);
      expect(existsSync(join(lineage, 'iterations', 'iteration-001.md'))).toBe(true);
      expect(existsSync(join(lineage, 'logs', 'fanout-lineage.out'))).toBe(true);
      expect(existsSync(join(dir, 'review-report.md'))).toBe(true);
      expect(existsSync(join(dir, 'rereview-state.json'))).toBe(true);
      const manifest = JSON.parse(readFileSync(join(dir, 'retention.json'), 'utf8'));
      expect(manifest.removed).toHaveLength(3);
      expect(manifest.bytesFreed).toBeGreaterThanOrEqual(3 * 1024);
    }
    expect(existsSync(join(newest, 'lineages', 'vibe-1', 'containment', 'baseline'))).toBe(true);
    expect(existsSync(join(newest, 'retention.json'))).toBe(false);
  });

  it('removes a symlinked bulk folder as a link and leaves its target alone', () => {
    const root = mkdtempSync(join(tmpdir(), 'retention-link-'));
    dirs.push(root);
    const outside = mkdtempSync(join(tmpdir(), 'retention-outside-'));
    dirs.push(outside);
    put(join(outside, 'keep.txt'), 'keep');
    const old = join(root, '20261207T010000Z');
    put(join(old, 'review-report.md'), '# report');
    mkdirSync(join(old, 'lineages', 'a'), { recursive: true });
    symlinkSync(outside, join(old, 'lineages', 'a', 'vibe-home'));
    archive(root, '20261209T010000Z');

    expect(run(['--archive-root', root]).status).toBe(0);
    expect(existsSync(join(old, 'lineages', 'a', 'vibe-home'))).toBe(false);
    expect(readFileSync(join(outside, 'keep.txt'), 'utf8')).toBe('keep');
  });

  it('removes a bulk folder that holds read-only folders, as a Vibe plugin cache does', () => {
    const root = mkdtempSync(join(tmpdir(), 'retention-readonly-'));
    dirs.push(root);
    const old = archive(root, '20261207T010000Z');
    const cache = join(old, 'lineages', 'vibe-1', 'vibe-home', 'logs', 'session', 'plugins', 'pkg');
    put(join(cache, 'skills', 'cli', 'SKILL.md'));
    chmodSync(join(cache, 'skills', 'cli', 'SKILL.md'), 0o400);
    chmodSync(join(cache, 'skills', 'cli'), 0o500);
    chmodSync(join(cache, 'skills'), 0o500);
    chmodSync(cache, 0o500);
    archive(root, '20261209T010000Z');

    const result = run(['--archive-root', root]);
    expect(result.stderr).toBe('');
    expect(result.status).toBe(0);
    expect(existsSync(join(old, 'lineages', 'vibe-1', 'vibe-home'))).toBe(false);
    expect(existsSync(join(old, 'lineages', 'vibe-1', 'iterations', 'iteration-001.md'))).toBe(true);
  });

  it('refuses to strip the newest archive and treats a missing archive root as nothing to do', () => {
    const refused = run(['--archive-root', tmpdir(), '--keep-whole', '0']);
    expect(refused.status).toBe(3);
    expect(JSON.parse(refused.stdout).status).toBe('refused');

    const missing = run(['--archive-root', join(tmpdir(), 'no-such-archive-root-xyz')]);
    expect(missing.status).toBe(0);
    expect(JSON.parse(missing.stdout)).toMatchObject({ kept: [], pruned: [] });
  });
});

describe('retention wiring', () => {
  const workflow = readFileSync(resolve(__dirname, '..', '..', '..', '..', '..', 'commands', 'deep', 'assets', 'deep-review.yaml'), 'utf8');
  const call = 'review-archive-retention.cjs --archive-root "{state_paths.archive_root}"';

  it('runs after both restart archive paths, and after the re-review plan', () => {
    expect(workflow.split(call)).toHaveLength(3);
    const lifecycle = workflow.indexOf('  step_apply_lifecycle_request:');
    const plan = workflow.indexOf('    rereview_plan:', lifecycle);
    const retention = workflow.indexOf('    archive_retention:', lifecycle);
    expect(plan).toBeGreaterThan(lifecycle);
    expect(retention).toBeGreaterThan(plan);
    expect(workflow.indexOf(call, workflow.indexOf('on_restart_choice:'))).toBeGreaterThan(0);
  });
});
