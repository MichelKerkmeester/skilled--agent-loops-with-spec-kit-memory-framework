// ───────────────────────────────────────────────────────────────────
// MODULE: Executor Audit Abort Tests
// ───────────────────────────────────────────────────────────────────

import { describe, expect, it } from 'vitest';

import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { runAuditedExecutorCommandAsync } from '../../lib/deep-loop/executor-audit.js';
import type { ExecutorConfig } from '../../lib/deep-loop/executor-config.js';

const posixIt = process.platform === 'win32' ? it.skip : it;

function cliClaudeExecutor(): ExecutorConfig {
  return {
    kind: 'cli-claude-code',
    model: 'claude-opus-4-6',
    reasoningEffort: 'high',
    serviceTier: null,
    sandboxMode: null,
    timeoutSeconds: 900,
  };
}

function processIsAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

async function waitFor(check: () => boolean, attempts = 100): Promise<void> {
  for (let attempt = 0; attempt < attempts; attempt += 1) {
    if (check()) return;
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

describe('executor-audit abort signal', () => {
  posixIt('ends a SIGTERM-ignoring child and its grandchild long before the timeout when the caller aborts', async () => {
    const tempDir = mkdtempSync(join(tmpdir(), 'executor-abort-'));
    const stateLogPath = join(tempDir, 'state.jsonl');
    const childScriptPath = join(tempDir, 'child.cjs');
    const pidsPath = join(tempDir, 'pids.json');
    try {
      writeFileSync(stateLogPath, '{"type":"event","event":"start"}\n', 'utf8');
      writeFileSync(
        childScriptPath,
        [
          "const { spawn } = require('node:child_process');",
          "const { writeFileSync } = require('node:fs');",
          "const grandchild = spawn(process.execPath, ['-e', \"process.on('SIGTERM', () => {}); setInterval(() => {}, 1000);\"], { stdio: 'ignore' });",
          "writeFileSync(process.argv[2], JSON.stringify({ child: process.pid, grandchild: grandchild.pid }));",
          "process.on('SIGTERM', () => {});",
          'setInterval(() => {}, 1000);',
          '',
        ].join('\n'),
        'utf8',
      );

      const controller = new AbortController();
      const started = Date.now();
      const running = runAuditedExecutorCommandAsync({
        command: process.execPath,
        args: [childScriptPath, pidsPath],
        cwd: tempDir,
        timeoutSeconds: 60,
        timeoutGraceMs: 100,
        stateLogPath,
        executor: cliClaudeExecutor(),
        iteration: 1,
        guardContext: { env: {}, ancestryCmdlines: [], statePaths: [] },
        abortSignal: controller.signal,
      });
      await waitFor(() => existsSync(pidsPath));
      controller.abort();
      const exitCode = await running;
      const elapsed = Date.now() - started;

      const pids = JSON.parse(readFileSync(pidsPath, 'utf8')) as { child: number; grandchild: number };
      await waitFor(() => !processIsAlive(pids.grandchild), 40);
      const records = readFileSync(stateLogPath, 'utf8').trimEnd().split('\n').map((line) => JSON.parse(line));
      expect(exitCode).toBe(0);
      expect(elapsed).toBeLessThan(15_000);
      expect(processIsAlive(pids.child)).toBe(false);
      expect(processIsAlive(pids.grandchild)).toBe(false);
      // An abort is not a timeout: the row says how the child ended.
      expect(records.at(-1)).toMatchObject({ event: 'dispatch_failure', reason: 'crash' });
      expect(String(records.at(-1).detail)).toContain('SIGKILL');
    } finally {
      rmSync(tempDir, { recursive: true, force: true });
    }
  }, 30_000);

  it('reports each stderr chunk as it arrives, before the child settles', async () => {
    const tempDir = mkdtempSync(join(tmpdir(), 'executor-activity-'));
    const stateLogPath = join(tempDir, 'state.jsonl');
    try {
      writeFileSync(stateLogPath, '{"type":"event","event":"start"}\n', 'utf8');
      const seen: number[] = [];
      const started = Date.now();
      await runAuditedExecutorCommandAsync({
        command: process.execPath,
        args: ['-e', "let n = 0; const t = setInterval(() => { process.stderr.write('tick\\n'); if (++n === 3) { clearInterval(t); setTimeout(() => {}, 300); } }, 100)"],
        cwd: tempDir,
        timeoutSeconds: 30,
        stateLogPath,
        executor: cliClaudeExecutor(),
        iteration: 1,
        guardContext: { env: {}, ancestryCmdlines: [], statePaths: [] },
        onStderrActivity: () => seen.push(Date.now() - started),
      });
      const settled = Date.now() - started;
      expect(seen.length).toBeGreaterThanOrEqual(1);
      // The first chunk is reported while the child still runs, not only when it ends.
      expect(seen[0]).toBeLessThan(settled - 200);
    } finally {
      rmSync(tempDir, { recursive: true, force: true });
    }
  }, 30_000);

  it('reports the spawned child pid once, before the child settles', async () => {
    const tempDir = mkdtempSync(join(tmpdir(), 'executor-spawn-'));
    const stateLogPath = join(tempDir, 'state.jsonl');
    const pidPath = join(tempDir, 'pid.txt');
    try {
      writeFileSync(stateLogPath, '{"type":"event","event":"start"}\n', 'utf8');
      const seen: Array<{ pid: number; alive: boolean }> = [];
      await runAuditedExecutorCommandAsync({
        command: process.execPath,
        args: ['-e', `require('node:fs').writeFileSync(${JSON.stringify(pidPath)}, String(process.pid)); setTimeout(() => {}, 300)`],
        cwd: tempDir,
        timeoutSeconds: 30,
        stateLogPath,
        executor: cliClaudeExecutor(),
        iteration: 1,
        guardContext: { env: {}, ancestryCmdlines: [], statePaths: [] },
        onSpawn: (pid) => seen.push({ pid, alive: processIsAlive(pid) }),
      });
      expect(seen).toHaveLength(1);
      expect(seen[0]?.alive).toBe(true);
      expect(String(seen[0]?.pid)).toBe(readFileSync(pidPath, 'utf8'));
    } finally {
      rmSync(tempDir, { recursive: true, force: true });
    }
  }, 30_000);

  posixIt('still waits for and records the child when the spawn callback throws', async () => {
    const tempDir = mkdtempSync(join(tmpdir(), 'executor-spawn-throw-'));
    const stateLogPath = join(tempDir, 'state.jsonl');
    const pidPath = join(tempDir, 'pid.txt');
    try {
      writeFileSync(stateLogPath, '{"type":"event","event":"start"}\n', 'utf8');
      const exitCode = await runAuditedExecutorCommandAsync({
        command: process.execPath,
        args: ['-e', `require('node:fs').writeFileSync(${JSON.stringify(pidPath)}, String(process.pid)); setTimeout(() => {}, 300)`],
        cwd: tempDir,
        timeoutSeconds: 30,
        stateLogPath,
        executor: cliClaudeExecutor(),
        iteration: 1,
        guardContext: { env: {}, ancestryCmdlines: [], statePaths: [] },
        onSpawn: () => {
          throw new Error('the caller could not record the child');
        },
      });
      expect(exitCode).toBe(0);
      const pid = Number(readFileSync(pidPath, 'utf8'));
      // The run waited for the child, so no detached child is left working once it resolves.
      expect(processIsAlive(pid)).toBe(false);
    } finally {
      rmSync(tempDir, { recursive: true, force: true });
    }
  }, 30_000);
});
