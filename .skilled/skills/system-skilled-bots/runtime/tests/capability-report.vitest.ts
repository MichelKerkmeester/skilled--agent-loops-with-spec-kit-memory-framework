// ───────────────────────────────────────────────────────────────────
// MODULE: Capability Report Tests
// ───────────────────────────────────────────────────────────────────
//
// The feature catalog names each feature's test files and the playbook its
// manual scenarios, and nothing joined them to a test run. The report reads
// both and a vitest JSON report and a cargo test log, runs no test itself and
// prints one row per feature. A feature passes only when every automated test
// it lists passed in the given results. One that lists none, or one whose
// test is missing from the results, reads as not run, never as a pass.

import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { cleanupTemp, tempDir } from './support.js';

afterEach(cleanupTemp);

const SCRIPT = resolve(import.meta.dirname, '..', '..', 'scripts', 'capability-report.cjs');
const REAL_CATALOG = resolve(import.meta.dirname, '..', '..', 'feature-catalog');
const RT = '.skilled/skills/system-skilled-bots/runtime';

function feature(dir: string, group: string, name: string, rows: string[]): void {
  mkdirSync(join(dir, group), { recursive: true });
  writeFileSync(join(dir, group, `${name}.md`), [
    '---', `title: "${name}"`, '---', `# ${name}`, '', '## 3. SOURCE FILES', '', '### Validation And Tests', '', '| File | Type | Role |', '|---|---|---|', ...rows, '', '---', '',
  ].join('\n'));
}

/** A catalog of five features covering every verdict, with the results that decide them. */
function world() {
  const dir = tempDir('bots-catalog-');
  writeFileSync(join(dir, 'feature-catalog.md'), '# root\n');
  feature(dir, 'runs', 'all-pass', [`| \`${RT}/tests/a.vitest.ts\` | Vitest | a |`, `| \`${RT}/bots-tui/tests/panes.rs\` | Integration | b |`, '| `x/manual.md` | Manual playbook | c |']);
  feature(dir, 'runs', 'one-fails', [`| \`${RT}/tests/a.vitest.ts\` | Vitest | a |`, `| \`${RT}/tests/b.vitest.ts\` | Vitest | b |`]);
  feature(dir, 'runs', 'manual-only', ['| `x/manual.md` | Manual playbook | c |', `| \`${RT}/tests/runner-support.ts\` | Test harness | d |`]);
  feature(dir, 'runs', 'missing-result', [`| \`${RT}/tests/a.vitest.ts\` | Vitest | a |`, `| \`${RT}/tests/never-ran.vitest.ts\` | Vitest | e |`]);
  feature(dir, 'runs', 'cargo-fails', [`| \`${RT}/bots-tui/tests/chat.rs\` | Integration | f |`]);
  const vitest = join(dir, 'vitest.json');
  writeFileSync(vitest, JSON.stringify({ testResults: [
    { name: `/abs/repo/${RT}/tests/a.vitest.ts`, status: 'passed' },
    { name: `/abs/repo/${RT}/tests/b.vitest.ts`, status: 'failed' },
  ] }));
  const cargo = join(dir, 'cargo.txt');
  writeFileSync(cargo, [
    '     Running tests/chat.rs (target/debug/deps/chat-1a2b)', 'test chat_send ... FAILED', 'test result: FAILED. 3 passed; 1 failed; 0 ignored',
    '     Running tests/panes.rs (target/debug/deps/panes-3c4d)', 'test result: ok. 12 passed; 0 failed; 0 ignored',
  ].join('\n'));
  return { dir, vitest, cargo };
}

function report(args: string[]) {
  const run = spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8' });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

describe('capability report', () => {
  it('prints one row per feature: pass only when every listed test passed, else fail or not run', () => {
    const w = world();
    const run = report(['--catalog', w.dir, '--vitest', w.vitest, '--cargo', w.cargo]);
    expect(run.stdout.split('\n').filter((line) => line !== '')).toEqual([
      'runs/all-pass        pass     automated 2/2  manual 1',
      'runs/cargo-fails     fail     automated 0/1  manual 0',
      'runs/manual-only     not run  automated 0/0  manual 1',
      'runs/missing-result  not run  automated 1/2  manual 0',
      'runs/one-fails       fail     automated 1/2  manual 0',
      'features 5: pass 1, fail 2, not run 2',
    ]);
    // A failing feature fails the report, so CI can gate on it.
    expect(run.status).toBe(1);
  });

  it('reads every test as not run when no results are given, and exits 0 since nothing failed', () => {
    const w = world();
    const run = report(['--catalog', w.dir, '--json']);
    expect(run.status).toBe(0);
    const parsed = JSON.parse(run.stdout) as { features: Array<{ feature: string; status: string; tests: Array<{ file: string; status: string }> }> };
    expect(parsed.features.map((row) => row.status)).toEqual(['not run', 'not run', 'not run', 'not run', 'not run']);
    expect(parsed.features[0]?.tests).toEqual([
      { file: `${RT}/tests/a.vitest.ts`, kind: 'vitest', status: 'not run' },
      { file: `${RT}/bots-tui/tests/panes.rs`, kind: 'cargo', status: 'not run' },
    ]);
  });

  it('reads the shipped catalog: every feature gets a row and none passes without results', () => {
    const run = report(['--catalog', REAL_CATALOG, '--json']);
    expect(run.status).toBe(0);
    const parsed = JSON.parse(run.stdout) as { features: Array<{ status: string }> };
    expect(parsed.features.length).toBeGreaterThanOrEqual(35);
    expect(parsed.features.every((row) => row.status === 'not run')).toBe(true);
  });

  it('refuses a missing catalog and a results file that does not read', () => {
    expect(report(['--catalog', '/nonexistent/catalog']).status).toBe(2);
    const w = world();
    writeFileSync(w.vitest, 'not json');
    const bad = report(['--catalog', w.dir, '--vitest', w.vitest]);
    expect(bad.status).toBe(2);
    expect(bad.stderr).toContain('capability-report: results-unreadable');
  });
});
