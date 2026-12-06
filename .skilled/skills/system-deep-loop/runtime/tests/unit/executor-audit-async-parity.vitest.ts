// ───────────────────────────────────────────────────────────────────
// MODULE: Executor Audit Async Parity Tests
// ───────────────────────────────────────────────────────────────────
//
// The asynchronous runner owns its child's process group and leaves the
// event loop free, so a caller that needs a heartbeat during a dispatch uses
// it. It must then give that caller everything the blocking runner gives:
// stdout in a file, the stdout and stderr sinks, the caller's environment
// keys behind the same gate, the completion check and the unavailable marker.

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { CLI_DISPATCH_STACK_ENV, runAuditedExecutorCommandAsync } from '../../lib/deep-loop/executor-audit.js';

import type { ExecutorConfig } from '../../lib/deep-loop/executor-config.js';

const dirs: string[] = [];

afterEach(() => {
  vi.restoreAllMocks();
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function temp(): string {
  const dir = mkdtempSync(join(tmpdir(), 'executor-async-parity-'));
  dirs.push(dir);
  return dir;
}

function codexExecutor(): ExecutorConfig {
  return { kind: 'cli-codex', model: 'gpt-5.5', reasoningEffort: 'high', serviceTier: null, sandboxMode: null, timeoutSeconds: 900 } as ExecutorConfig;
}

function base(dir: string, script: string) {
  writeFileSync(join(dir, 'state.jsonl'), '{"type":"event","event":"start"}\n', { flag: 'a' });
  return {
    command: process.execPath,
    args: ['-e', script],
    cwd: dir,
    timeoutSeconds: 20,
    stateLogPath: join(dir, 'state.jsonl'),
    executor: codexExecutor(),
    iteration: 1,
    guardContext: { env: { PATH: process.env.PATH, [CLI_DISPATCH_STACK_ENV]: '' }, ancestryCmdlines: [], statePaths: [] },
  };
}

function lastRow(dir: string): Record<string, unknown> | null {
  let text = '';
  try {
    text = readFileSync(join(dir, 'state.jsonl'), 'utf8');
  } catch {
    return null;
  }
  const lines = text.trimEnd().split('\n').filter(Boolean);
  return lines.length === 0 ? null : (JSON.parse(lines.at(-1) as string) as Record<string, unknown>);
}

describe('async audited runner parity', () => {
  it('writes stdout to the named file and hands both streams to the sinks, echoing neither', async () => {
    const dir = temp();
    const stdoutLogPath = join(dir, 'out', 'stdout.log');
    const seen: { stdout: string[]; stderr: string[] } = { stdout: [], stderr: [] };
    const written = vi.spyOn(process.stderr, 'write');
    await runAuditedExecutorCommandAsync({
      ...base(dir, "process.stdout.write('hello out\\n'); process.stderr.write('hello err\\n')"),
      stdoutLogPath,
      echoStdout: false,
      onStdout: (text) => seen.stdout.push(text),
      onStderr: (text) => seen.stderr.push(text),
    });
    expect(readFileSync(stdoutLogPath, 'utf8')).toBe('hello out\n');
    expect(seen).toEqual({ stdout: ['hello out\n'], stderr: ['hello err\n'] });
    expect(written.mock.calls.map((call) => String(call[0])).join('')).not.toContain('hello err');
  });

  it('passes the caller environment keys to the child and refuses a key outside the gate', async () => {
    const dir = temp();
    const stdoutLogPath = join(dir, 'stdout.log');
    await runAuditedExecutorCommandAsync({
      ...base(dir, 'process.stdout.write(String(process.env.UTCP_CONFIG_FILE))'),
      stdoutLogPath,
      echoStdout: false,
      dispatchEnv: { UTCP_CONFIG_FILE: '/run/utcp.json' },
      dispatchEnvKeys: ['UTCP_CONFIG_FILE'],
    });
    expect(readFileSync(stdoutLogPath, 'utf8')).toBe('/run/utcp.json');
    await expect(
      runAuditedExecutorCommandAsync({ ...base(dir, ''), dispatchEnv: { PATH: '/tmp' }, dispatchEnvKeys: ['UTCP_CONFIG_FILE'] }),
    ).rejects.toThrow('dispatchEnv key PATH is not allowed for cli-codex');
  });

  it('records a clean exit the completion check rejects as a crash', async () => {
    const dir = temp();
    await runAuditedExecutorCommandAsync({
      ...base(dir, "process.stdout.write('plugin failed to load')"),
      echoStdout: false,
      completionCheck: (_exit, stdout) => (stdout.includes('plugin failed') ? 'plugin did not load' : null),
    });
    expect(lastRow(dir)).toMatchObject({ event: 'dispatch_failure', reason: 'crash', detail: 'plugin did not load' });
  });

  it('marks provider quota output as executor unavailable', { timeout: 30_000 }, async () => {
    const dir = temp();
    await runAuditedExecutorCommandAsync({
      ...base(dir, "process.stderr.write('resource_exhausted'); process.exit(1)"),
      echoStdout: false,
      onStderr: () => {},
    });
    expect(lastRow(dir)).toMatchObject({ event: 'dispatch_failure', executorUnavailable: true, matchedMarker: 'resource_exhausted' });
  });

  it('still kills a grandchild that ignores SIGTERM when the leader itself died on SIGTERM', { timeout: 30_000 }, async () => {
    const dir = temp();
    const pids = join(dir, 'pids.json');
    const script = [
      "const { spawn } = require('node:child_process');",
      "const { writeFileSync } = require('node:fs');",
      "const grandchild = spawn(process.execPath, ['-e', \"process.on('SIGTERM', () => {}); setInterval(() => {}, 1000);\"], { stdio: 'ignore' });",
      `writeFileSync(${JSON.stringify(pids)}, JSON.stringify({ grandchild: grandchild.pid }));`,
      'setInterval(() => {}, 1000);',
    ].join('\n');
    await runAuditedExecutorCommandAsync({ ...base(dir, script), timeoutSeconds: 1, timeoutGraceMs: 300, echoStdout: false, onStderr: () => {} });
    const { grandchild } = JSON.parse(readFileSync(pids, 'utf8')) as { grandchild: number };
    let alive = true;
    for (let attempt = 0; attempt < 40 && alive; attempt += 1) {
      await new Promise((resolve) => setTimeout(resolve, 100));
      try {
        process.kill(grandchild, 0);
      } catch {
        alive = false;
      }
    }
    if (alive) process.kill(grandchild, 'SIGKILL');
    expect(alive).toBe(false);
  });
});
