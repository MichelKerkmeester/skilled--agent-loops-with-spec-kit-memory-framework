// ───────────────────────────────────────────────────────────────────
// MODULE: Bounded Re-review
// ───────────────────────────────────────────────────────────────────

import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

import { afterEach, beforeEach, describe, expect, it } from 'vitest';

const require = createRequire(import.meta.url);
const SCRIPT = resolve(__dirname, '../../scripts/rereview.cjs');

type Snapshot = { head: string | null; dirty: Record<string, string | null>; excludes: string[] };
type Decision = { outcome: string; stopReason: string | null; rereviewGeneration: number; cap: number; distinctActiveP1: number; followUps: unknown[] };

const { takeSnapshot, changedSince, planRereview, decideGeneration } = require(SCRIPT) as {
  takeSnapshot: (root: string, excludes?: string[]) => Snapshot;
  changedSince: (root: string, prior: Snapshot, current: Snapshot) => string[];
  planRereview: (options: { priorDir: string; root: string; cap?: number | null; afterStall?: boolean; excludes?: string[] }) => { plan: Record<string, unknown>; snapshot: Snapshot };
  decideGeneration: (options: { registry: unknown; verdict: string; failedGateIds?: string[]; plan?: Record<string, unknown> | null; cap?: number | null; iterations?: number | null }) => Decision;
};

let root: string;

function sh(args: string[]) {
  const result = spawnSync('git', ['-C', root, ...args], { encoding: 'utf8' });
  if (result.status !== 0) throw new Error(result.stderr);
  return result.stdout;
}

function write(relPath: string, content: string) {
  mkdirSync(join(root, relPath, '..'), { recursive: true });
  writeFileSync(join(root, relPath), content);
}

function finding(id: string, severity: string, file: string, title: string) {
  return { findingId: id, severity, status: 'active', file, title };
}

// A finished prior generation as the workflow leaves it: a snapshot taken at its
// start, a registry, and the decision written after synthesis.
function writePrior(dir: string, snapshot: Snapshot, state: Record<string, unknown>, findings: unknown[] = []) {
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, 'rereview-snapshot.json'), JSON.stringify(snapshot));
  writeFileSync(join(dir, 'rereview-state.json'), JSON.stringify(state));
  writeFileSync(join(dir, 'deep-review-findings-registry.json'), JSON.stringify({ openFindings: findings }));
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), 'rereview-'));
  sh(['init', '-q']);
  sh(['config', 'user.email', 'test@example.invalid']);
  sh(['config', 'user.name', 'test']);
  write('src/a.js', 'a1\n');
  write('src/b.js', 'b1\n');
  write('docs/guide.md', 'g1\n');
  sh(['add', '-A']);
  sh(['commit', '-q', '-m', 'base']);
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

describe('snapshot and changed files', () => {
  it('finds committed, dirty and untracked changes and skips unchanged and excluded files', () => {
    write('src/b.js', 'b-dirty\n');
    write('review/state.json', '{}');
    const prior = takeSnapshot(root, ['review']);
    expect(Object.keys(prior.dirty)).toEqual(['src/b.js']);

    write('src/a.js', 'a2\n');
    sh(['commit', '-q', '-am', 'fix a']);
    write('docs/new.md', 'new\n');
    write('review/state.json', '{"changed":true}');
    const current = takeSnapshot(root, ['review']);

    expect(changedSince(root, prior, current)).toEqual(['docs/new.md', 'src/a.js']);
  });

  it('counts a dirty file reverted to its committed content as changed', () => {
    write('src/b.js', 'b-dirty\n');
    const prior = takeSnapshot(root);
    write('src/b.js', 'b1\n');
    const current = takeSnapshot(root);

    expect(changedSince(root, prior, current)).toEqual(['src/b.js']);
  });

  it('leaves a deleted file out of the changed files', () => {
    const prior = takeSnapshot(root);
    rmSync(join(root, 'src/b.js'));
    write('src/a.js', 'a2\n');
    const current = takeSnapshot(root);

    expect(current.dirty['src/b.js']).toBeNull();
    expect(changedSince(root, prior, current)).toEqual(['src/a.js']);
  });
});

describe('planRereview', () => {
  it('scopes generation 2 to changed files plus the prior P0 and P1 finding files', () => {
    const priorDir = join(root, 'review-archive', 'g1');
    writePrior(priorDir, takeSnapshot(root, ['review', 'review-archive']), { rereviewGeneration: 1, cap: 3, outcome: 'fixAndRerun', distinctActiveP0: 0, distinctActiveP1: 2 }, [
      finding('F1', 'P1', 'docs/guide.md', 'The guide names a removed flag'),
      finding('F2', 'P2', 'src/b.js', 'A comment is stale'),
    ]);
    write('src/a.js', 'a-fixed\n');

    const { plan } = planRereview({ priorDir, root, excludes: ['review', 'review-archive'] });

    expect(plan.generation).toBe(2);
    expect(plan.cap).toBe(3);
    expect(plan.changedFiles).toEqual(['src/a.js']);
    expect(plan.priorFindingFiles).toEqual(['docs/guide.md']);
    expect(plan.scope).toEqual(['docs/guide.md', 'src/a.js']);
    expect(plan.priorDistinctActiveP1).toBe(2);
  });

  it('refuses a prior generation that did not finish through the workflow', () => {
    const priorDir = join(root, 'review-archive', 'direct');
    mkdirSync(priorDir, { recursive: true });

    expect(() => planRereview({ priorDir, root })).toThrow(/finished synthesis through \/deep:review/);
  });

  it('refuses past the cap, after a clean prior and after a stall unless overridden', () => {
    const snapshot = takeSnapshot(root);
    const capDir = join(root, 'p-cap');
    writePrior(capDir, snapshot, { rereviewGeneration: 3, cap: 3, outcome: 'fixAndRerun' });
    expect(() => planRereview({ priorDir: capDir, root })).toThrow(/pass the cap of 3/);
    expect(planRereview({ priorDir: capDir, root, cap: 4 }).plan.capRaised).toBe(true);

    const cleanDir = join(root, 'p-clean');
    writePrior(cleanDir, snapshot, { rereviewGeneration: 1, cap: 3, outcome: 'clean' });
    expect(() => planRereview({ priorDir: cleanDir, root })).toThrow(/nothing to re-review/);

    const stallDir = join(root, 'p-stall');
    writePrior(stallDir, snapshot, { rereviewGeneration: 2, cap: 3, outcome: 'stalled' });
    expect(() => planRereview({ priorDir: stallDir, root })).toThrow(/--after-stall/);
    expect(planRereview({ priorDir: stallDir, root, afterStall: true }).plan.generation).toBe(3);
  });

  it('refuses a prior generation that ran no iteration', () => {
    const notRunDir = join(root, 'p-notrun');
    writePrior(notRunDir, takeSnapshot(root), { rereviewGeneration: 1, cap: 3, outcome: 'notRun' });
    write('src/a.js', 'a-fixed\n');

    expect(() => planRereview({ priorDir: notRunDir, root })).toThrow(/ran no iteration/);
  });

  it('refuses an empty scope and drops a deleted prior finding file', () => {
    const priorDir = join(root, 'p-empty');
    writePrior(priorDir, takeSnapshot(root, ['p-empty']), { rereviewGeneration: 1, cap: 3, outcome: 'fixAndRerun' }, [
      finding('F1', 'P1', 'src/b.js', 'The parser drops the last line'),
    ]);
    rmSync(join(root, 'src/b.js'));
    sh(['commit', '-q', '-am', 'remove b']);

    expect(() => planRereview({ priorDir, root, excludes: ['p-empty'] })).toThrow(/Nothing to re-review/);
  });
});

describe('decideGeneration', () => {
  const p1 = finding('X', 'P1', 'docs/guide.md', 'The guide names a removed flag');

  it('calls a 0/0 generation clean only with a PASS verdict and no failed gate', () => {
    expect(decideGeneration({ registry: { openFindings: [] }, verdict: 'PASS' }).outcome).toBe('clean');
    const failedCoverage = decideGeneration({ registry: { openFindings: [] }, verdict: 'FAIL', failedGateIds: ['dimensionCoverageGate'] });
    expect(failedCoverage.outcome).toBe('fixAndRerun');
  });

  it('stops at the cap with follow-ups and never passes', () => {
    const decision = decideGeneration({ registry: { openFindings: [p1] }, verdict: 'CONDITIONAL', plan: { generation: 3, cap: 3, priorDistinctActiveP0: 0, priorDistinctActiveP1: 4 } });

    expect(decision.outcome).toBe('capReached');
    expect(decision.stopReason).toBe('rereviewCapReached');
    expect(decision.followUps).toHaveLength(1);
  });

  it('stalls when the distinct count does not fall, counting repeated rows once', () => {
    const repeated = [
      finding('A', 'P1', 'docs/guide.md', 'The guide names a removed flag'),
      finding('B', 'P1', 'docs/guide.md', 'The guide still names the removed flag'),
      finding('C', 'P1', 'src/a.js', 'The parser drops the last line'),
    ];
    const falling = decideGeneration({ registry: { openFindings: repeated }, verdict: 'CONDITIONAL', plan: { generation: 2, cap: 3, priorDistinctActiveP0: 0, priorDistinctActiveP1: 3 } });
    expect(falling.distinctActiveP1).toBe(2);
    expect(falling.outcome).toBe('fixAndRerun');

    const flat = decideGeneration({ registry: { openFindings: repeated }, verdict: 'CONDITIONAL', plan: { generation: 2, cap: 3, priorDistinctActiveP0: 0, priorDistinctActiveP1: 2 } });
    expect(flat.outcome).toBe('stalled');
    expect(flat.stopReason).toBe('rereviewStalled');
  });

  it('records a generation that ran no iteration as notRun, never clean', () => {
    const decision = decideGeneration({ registry: { openFindings: [] }, verdict: 'PASS', iterations: 0 });

    expect(decision.outcome).toBe('notRun');
    expect(decision.stopReason).toBeNull();
  });
});

describe('command line', () => {
  it('prints a refusal as JSON with exit 3 and writes the decision and report section', () => {
    const missing = spawnSync(process.execPath, [SCRIPT, 'plan', '--prior', join(root, 'none'), '--root', root, '--out', join(root, 'p.json'), '--snapshot-out', join(root, 's.json')], { encoding: 'utf8' });
    expect(missing.status).toBe(3);
    expect(JSON.parse(missing.stdout).reason).toBe('prior_not_through_workflow');

    const packet = join(root, 'review');
    mkdirSync(packet, { recursive: true });
    writeFileSync(join(packet, 'deep-review-findings-registry.json'), JSON.stringify({ openFindings: [] }));
    writeFileSync(join(packet, 'review-report.md'), '# Report\n');
    const decided = spawnSync(process.execPath, [SCRIPT, 'decide', '--packet', packet, '--verdict', 'PASS', '--failed-gates', '[]', '--report', join(packet, 'review-report.md')], { encoding: 'utf8' });

    expect(decided.status).toBe(0);
    expect(JSON.parse(decided.stdout).outcome).toBe('clean');
    expect(JSON.parse(readFileSync(join(packet, 'rereview-state.json'), 'utf8')).rereviewGeneration).toBe(1);
    expect(readFileSync(join(packet, 'review-report.md'), 'utf8')).toContain('## Re-review Decision');

    const idle = spawnSync(process.execPath, [SCRIPT, 'decide', '--packet', packet, '--verdict', 'PASS', '--iterations', '0', '--out', join(root, 'idle.json')], { encoding: 'utf8' });
    expect(idle.status).toBe(0);
    expect(JSON.parse(idle.stdout).outcome).toBe('notRun');

    const bad = spawnSync(process.execPath, [SCRIPT, 'decide', '--packet', packet, '--verdict', 'PASS', '--failed-gates', 'nope'], { encoding: 'utf8' });
    expect(bad.status).toBe(3);
  });
});
