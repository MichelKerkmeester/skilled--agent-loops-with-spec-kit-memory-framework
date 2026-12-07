// ───────────────────────────────────────────────────────────────────
// MODULE: Executor Audit Async Fault Tests
// ───────────────────────────────────────────────────────────────────
//
// Three ways the asynchronous runner could fail its caller after a dispatch:
// a caller that exits inside the kill grace must still see the group killed,
// a prompt the child never reads must not crash the caller with EPIPE, and an
// error while the run is wrapped up must reach the caller as a rejection, not
// as an uncaught exception that ends the process.

import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { afterEach, describe, expect, it } from 'vitest';

import { CLI_DISPATCH_STACK_ENV, runAuditedExecutorCommandAsync } from '../../lib/deep-loop/executor-audit.js';

import type { ExecutorConfig } from '../../lib/deep-loop/executor-config.js';

const runtimeRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const executorAuditModule = join(runtimeRoot, 'lib', 'deep-loop', 'executor-audit.ts');
const dirs: string[] = [];

afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function temp(): string {
  const dir = mkdtempSync(join(tmpdir(), 'executor-async-faults-'));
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
    echoStdout: false,
    onStderr: () => {},
    guardContext: { env: { PATH: process.env.PATH, [CLI_DISPATCH_STACK_ENV]: '' }, ancestryCmdlines: [], statePaths: [] },
  };
}

function lastRow(dir: string): Record<string, unknown> {
  const lines = readFileSync(join(dir, 'state.jsonl'), 'utf8').trimEnd().split('\n').filter(Boolean);
  return JSON.parse(lines.at(-1) as string) as Record<string, unknown>;
}

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

/** A caller that runs one timed-out dispatch and then lets its own process end. */
const CALLER_SCRIPT = `
import { pathToFileURL } from 'node:url';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
const [modulePath, dir, graceMs] = process.argv.slice(2);
const lib = await import(pathToFileURL(modulePath).href);
const pids = join(dir, 'pids.json');
const script = [
  "const { spawn } = require('node:child_process');",
  "const { writeFileSync } = require('node:fs');",
  "const grandchild = spawn(process.execPath, ['-e', \\"process.on('SIGTERM', () => {}); setInterval(() => {}, 1000);\\"], { stdio: 'ignore' });",
  'writeFileSync(' + JSON.stringify(pids) + ', JSON.stringify({ grandchild: grandchild.pid }));',
  "setTimeout(() => process.exit(0), 200000);",
].join('\\n');
writeFileSync(join(dir, 'state.jsonl'), '{"type":"event","event":"start"}\\n', { flag: 'a' });
await lib.runAuditedExecutorCommandAsync({
  command: process.execPath, args: ['-e', script], cwd: dir, timeoutSeconds: 1, timeoutGraceMs: Number(graceMs),
  stateLogPath: join(dir, 'state.jsonl'),
  executor: { kind: 'cli-codex', model: 'gpt-5.5', reasoningEffort: 'high', serviceTier: null, sandboxMode: null, timeoutSeconds: 900 },
  iteration: 1, echoStdout: false, onStderr: () => {},
  guardContext: { env: { PATH: process.env.PATH, [lib.CLI_DISPATCH_STACK_ENV]: '' }, ancestryCmdlines: [], statePaths: [] },
});
console.log(JSON.stringify({ returned: true, grandchild: JSON.parse(readFileSync(pids, 'utf8')).grandchild }));
`;

describe('async audited runner faults', () => {
  it('kills a SIGTERM-ignoring grandchild even when the caller has nothing left to do inside the grace', { timeout: 30_000 }, async () => {
    const dir = temp();
    const scriptPath = join(dir, 'caller.mjs');
    writeFileSync(scriptPath, CALLER_SCRIPT);
    const graceMs = 2_000;
    const child = spawn(process.execPath, ['--import', 'tsx', scriptPath, executorAuditModule, dir, String(graceMs)], {
      cwd: runtimeRoot,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stdout = '';
    let stderr = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (chunk: string) => { stdout += chunk; });
    child.stderr.on('data', (chunk: string) => { stderr += chunk; });
    const exitCode = await new Promise<number | null>((resolveExit) => child.on('exit', (code) => resolveExit(code)));
    expect(exitCode, stderr).toBe(0);
    const { grandchild } = JSON.parse(stdout.trim().split('\n').pop() as string) as { grandchild: number };

    // The caller has exited. Give the grace time to have run out, then look.
    await new Promise((resolveWait) => setTimeout(resolveWait, graceMs + 1_500));
    const survived = alive(grandchild);
    if (survived) process.kill(grandchild, 'SIGKILL');
    expect(survived).toBe(false);
  });

  it('records a crash, not an EPIPE crash of the caller, when the child exits without reading a large prompt', { timeout: 30_000 }, async () => {
    const dir = temp();
    const exit = await runAuditedExecutorCommandAsync({ ...base(dir, 'process.exit(3)'), input: 'x'.repeat(2_000_000) });
    expect(exit).toBe(0);
    expect(lastRow(dir)).toMatchObject({ event: 'dispatch_failure', reason: 'crash', detail: 'executor exited with status 3' });
  });

  it('rejects with the error thrown while the run is wrapped up', { timeout: 30_000 }, async () => {
    const dir = temp();
    await expect(
      runAuditedExecutorCommandAsync({
        ...base(dir, "process.stdout.write('done')"),
        onStdout: () => {
          throw new Error('stdout sink failed');
        },
      }),
    ).rejects.toThrow('stdout sink failed');
  });
});
