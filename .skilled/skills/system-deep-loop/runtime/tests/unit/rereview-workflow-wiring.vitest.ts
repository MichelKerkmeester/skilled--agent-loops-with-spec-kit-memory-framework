// ───────────────────────────────────────────────────────────────────
// MODULE: Bounded Re-review Workflow Wiring
// ───────────────────────────────────────────────────────────────────

// The re-review mode lives in the review workflow asset as text: a plan step
// after the restart archive, a snapshot for every other run, the plan's scope in
// both scope-discovery steps, the rereview block in both config writers and a
// decision after synthesis. These cases read the asset and run the plan step's
// shell against temp folders, so a refusal is shown to put the archive back.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { afterEach, describe, expect, it } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(here, '..', '..', '..', '..', '..', '..');
const WORKFLOW = resolve(REPO_ROOT, '.skilled', 'commands', 'deep', 'assets', 'deep-review.yaml');
const text = readFileSync(WORKFLOW, 'utf8');
const lines = text.split('\n');

const tempDirs: string[] = [];
afterEach(() => {
  for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

// The lines of one mapping key, from its own line to the next key at the same
// or a shallower indent.
function blockOf(key: string): string {
  const start = lines.findIndex((line) => new RegExp(`^\\s*${key}:\\s*$`).test(line));
  expect(start, `${key} is missing`).toBeGreaterThanOrEqual(0);
  const indent = lines[start].search(/\S/);
  let end = start + 1;
  while (end < lines.length && (lines[end].trim() === '' || lines[end].search(/\S/) > indent)) end += 1;
  return lines.slice(start, end).join('\n');
}

function lineOf(key: string): number {
  return lines.findIndex((line) => new RegExp(`^\\s*${key}:\\s*$`).test(line));
}

// The literal block under `command: |` inside a step block.
function commandOf(block: string, key = 'command'): string {
  const blockLines = block.split('\n');
  const start = blockLines.findIndex((line) => new RegExp(`^\\s*${key}: \\|\\s*$`).test(line));
  expect(start, `${key} block is missing`).toBeGreaterThanOrEqual(0);
  const indent = blockLines[start + 1].search(/\S/);
  const body: string[] = [];
  for (const line of blockLines.slice(start + 1)) {
    if (line.trim() !== '' && line.search(/\S/) < indent) break;
    body.push(line.slice(indent));
  }
  return body.join('\n');
}

describe('re-review bindings', () => {
  it('declares the three flags as user inputs', () => {
    const inputs = blockOf('user_inputs');
    expect(inputs).toMatch(/^\s+rereview: /m);
    expect(inputs).toMatch(/^\s+rereview_cap: /m);
    expect(inputs).toMatch(/^\s+rereview_after_stall: /m);
  });
});

describe('re-review plan after the restart archive', () => {
  it('moves the archive back and exits 3 when the plan refuses', () => {
    const block = blockOf('rereview_plan');
    expect(blockOf('step_apply_lifecycle_request')).toContain('rereview_plan:');
    const command = commandOf(block);

    const spec = mkdtempSync(join(tmpdir(), 'rereview-wiring-'));
    tempDirs.push(spec);
    const packet = join(spec, 'review');
    const archived = join(spec, 'review-archive', '20261209T000000Z');
    mkdirSync(archived, { recursive: true });
    writeFileSync(join(archived, 'deep-review-config.json'), '{}');
    mkdirSync(packet, { recursive: true });

    const rendered = command
      .replaceAll('{archived_path}', archived)
      .replaceAll('{repo_root}', REPO_ROOT)
      .replaceAll('{state_paths.packet_dir}', packet)
      .replaceAll('{artifact_root_dir}', packet)
      .replaceAll('{spec_folder}', spec);
    expect(rendered).not.toMatch(/\{[a-z_.]+\}/);

    const result = spawnSync('bash', ['-c', rendered], { cwd: REPO_ROOT, encoding: 'utf8' });

    expect(result.status).toBe(3);
    expect(JSON.parse(result.stdout.trim().split('\n').pop() as string).reason).toBe('prior_not_through_workflow');
    expect(existsSync(archived)).toBe(false);
    expect(existsSync(join(packet, 'deep-review-config.json'))).toBe(true);
  });
});

describe('re-review snapshot, scope, config and decision', () => {
  it('snapshots every other run once, on the fan-out root and on the single-executor path', () => {
    for (const key of ['step_fanout_rereview_snapshot', 'step_rereview_snapshot']) {
      const block = blockOf(key);
      expect(block).toContain('rereview.cjs snapshot');
      expect(block).toMatch(/skip_when: .*rereview-snapshot\.json/);
    }
    expect(lineOf('step_fanout_rereview_snapshot')).toBeLessThan(lineOf('step_fanout_scope_discovery'));
    expect(lineOf('step_create_config')).toBeLessThan(lineOf('step_rereview_snapshot'));
    expect(lineOf('step_rereview_snapshot')).toBeLessThan(lineOf('phase_loop'));
  });

  it('uses the plan scope in both scope-discovery steps and writes the rereview block in both config writers', () => {
    expect(blockOf('step_scope_discovery')).toContain('rereview-plan.json');
    expect(blockOf('step_fanout_scope_discovery')).toContain('rereview-plan.json');
    expect(blockOf('step_create_config')).toMatch(/^\s+rereview: .*priorFindingCount/m);
    expect(blockOf('step_fanout_root_config')).toMatch(/^\s+rereview: .*priorFindingCount/m);
  });

  it('decides the generation after the convergence report on the root only', () => {
    const block = blockOf('step_rereview_decide');
    expect(lineOf('step_convergence_report')).toBeLessThan(lineOf('step_rereview_decide'));
    expect(lineOf('step_rereview_decide')).toBeLessThan(lineOf('step_update_config_status'));
    expect(block).toMatch(/skip_when: "config\.fanout_lineage_artifact_dir is present"/);
    expect(block).toContain('rereview.cjs decide');
    expect(block).toContain('--iterations "{iteration_count}"');
    expect(blockOf('completion')).toContain('{rereview_outcome}');
  });
});
