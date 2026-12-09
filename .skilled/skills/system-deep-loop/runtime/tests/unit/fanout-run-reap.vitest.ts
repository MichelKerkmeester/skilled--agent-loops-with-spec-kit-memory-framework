// ───────────────────────────────────────────────────────────────────
// MODULE: Fan-out Finished-Lineage Reap
// ───────────────────────────────────────────────────────────────────

// A lineage that reached a legal stop, finished synthesis and wrote its report can
// still hang without exiting. The runner reaps it only when every completion check
// passes for this attempt and its artifacts stay unchanged through a grace window;
// silence or a stall warning alone never counts. These cases build lineage folders
// and run a real child process that never exits.

import { mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { checkLineageCompletion } from '../../lib/deep-loop/lineage-timestamp-window.js';

const requireCjs = createRequire(import.meta.url);
const fanoutRunScript = resolve(__dirname, '../../scripts/fanout-run.cjs');

type Readiness = { ready: boolean; reason: string; signature: string | null };
type ProcessResult = { status: number | null; signal: string | null; reaped?: { signal: string | null; graceMs: number } };

const { lineageReapReadiness, runLineageProcess } = requireCjs(fanoutRunScript) as {
  lineageReapReadiness: (options: {
    loopType: string;
    lineageDir: string;
    windowStartIso: string;
    nowIso: string;
    checkCompletion: typeof checkLineageCompletion;
  }) => Readiness;
  runLineageProcess: (command: string, args: string[], opts: Record<string, unknown>) => Promise<ProcessResult>;
};

const tempDirs: string[] = [];
afterEach(() => {
  for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

const WINDOW_START = '2026-12-09T10:00:00.000Z';
const NOW = '2026-12-09T10:30:00.000Z';
const at = (minute: number) => `2026-12-09T10:${String(minute).padStart(2, '0')}:00.000Z`;

// A review lineage as the workflow leaves it once it stopped legally and closed out.
function finishedLineage(rows?: Record<string, unknown>[]): string {
  const dir = mkdtempSync(join(tmpdir(), 'reap-lineage-'));
  tempDirs.push(dir);
  writeFileSync(join(dir, 'deep-review-config.json'), JSON.stringify({ mode: 'review', status: 'complete' }));
  const state = rows ?? [
    { type: 'iteration', iteration: 1, timestamp: at(5) },
    { type: 'event', event: 'terminal_gates', stopReason: 'converged', timestamp: at(20) },
    { type: 'event', event: 'synthesis_complete', timestamp: at(22) },
  ];
  writeFileSync(join(dir, 'deep-review-state.jsonl'), state.map((row) => JSON.stringify(row)).join('\n') + '\n');
  writeFileSync(join(dir, 'review-report.md'), '# Review report\n');
  return dir;
}

function readiness(lineageDir: string): Readiness {
  return lineageReapReadiness({ loopType: 'review', lineageDir, windowStartIso: WINDOW_START, nowIso: NOW, checkCompletion: checkLineageCompletion });
}

describe('lineageReapReadiness', () => {
  it('is ready when the lineage stopped legally, closed out and wrote its report in this attempt', () => {
    const result = readiness(finishedLineage());
    expect(result.ready).toBe(true);
    expect(result.signature).toEqual(expect.any(String));
  });

  it('is not ready when synthesis reported itself incomplete', () => {
    const dir = finishedLineage([
      { type: 'iteration', iteration: 1, timestamp: at(5) },
      { type: 'event', event: 'terminal_gates', stopReason: 'converged', timestamp: at(20) },
      { type: 'event', event: 'synthesis_complete', timestamp: at(21) },
      { type: 'event', event: 'synthesis_incomplete', timestamp: at(22) },
    ]);
    expect(readiness(dir)).toMatchObject({ ready: false, signature: null });
    expect(readiness(dir).reason).toMatch(/synthesis/);
  });

  it('is not ready on a report or a stop left by an earlier attempt', () => {
    const staleReport = finishedLineage();
    const before = new Date('2026-12-09T09:00:00.000Z');
    utimesSync(join(staleReport, 'review-report.md'), before, before);
    expect(readiness(staleReport).ready).toBe(false);
    expect(readiness(staleReport).reason).toMatch(/review-report\.md/);

    const staleStop = finishedLineage([
      { type: 'iteration', iteration: 1, timestamp: '2026-12-09T09:05:00.000Z' },
      { type: 'event', event: 'terminal_gates', stopReason: 'converged', timestamp: '2026-12-09T09:20:00.000Z' },
      { type: 'event', event: 'synthesis_complete', timestamp: '2026-12-09T09:22:00.000Z' },
    ]);
    expect(readiness(staleStop).ready).toBe(false);
  });

  it('is not ready while the config is not complete', () => {
    const dir = finishedLineage();
    writeFileSync(join(dir, 'deep-review-config.json'), JSON.stringify({ mode: 'review', status: 'initialized' }));
    expect(readiness(dir).ready).toBe(false);
  });
});

describe('runLineageProcess reap', () => {
  const hang = ['-e', 'setInterval(() => {}, 1000)'];

  it('reaps a finished child that never exits and reports it as a clean exit', async () => {
    const result = await runLineageProcess(process.execPath, hang, {
      timeoutMs: 20_000,
      maxBuffer: 1024 * 1024,
      reapProbe: () => 'stable-signature',
      reapGraceMs: 200,
      reapPollMs: 40,
    });

    expect(result.status).toBe(0);
    expect(result.signal).toBeNull();
    expect(result.reaped).toMatchObject({ graceMs: 200 });
  });

  it('kills a reaped child that ignores SIGTERM', async () => {
    const stubborn = ['-e', "process.on('SIGTERM', () => {}); setInterval(() => {}, 1000)"];
    const result = await runLineageProcess(process.execPath, stubborn, {
      timeoutMs: 20_000,
      maxBuffer: 1024 * 1024,
      reapProbe: () => 'stable-signature',
      reapGraceMs: 200,
      reapPollMs: 40,
      reapKillAfterMs: 300,
    });

    expect(result.status).toBe(0);
    expect(result.reaped).toMatchObject({ signal: 'SIGKILL' });
  });

  it('never reaps while the artifacts keep changing, so the timeout still fails it', async () => {
    let tick = 0;
    const result = await runLineageProcess(process.execPath, hang, {
      timeoutMs: 1_200,
      maxBuffer: 1024 * 1024,
      reapProbe: () => `changing-${tick += 1}`,
      reapGraceMs: 200,
      reapPollMs: 40,
    });

    expect(result.reaped).toBeUndefined();
    expect(result.signal).toBe('SIGTERM');
    expect(result.status).toBeNull();
  });
});
