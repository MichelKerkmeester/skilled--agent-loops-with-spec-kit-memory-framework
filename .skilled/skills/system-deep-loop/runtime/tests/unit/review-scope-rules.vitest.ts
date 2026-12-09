// ───────────────────────────────────────────────────────────────────
// MODULE: Review Scope Rules
// ───────────────────────────────────────────────────────────────────

// Two scope rules live as workflow and prompt text. A first review sweeps the
// docs that describe what the packet changed into scope and records why each
// file entered. Every review treats a packet doc's record of earlier review
// rounds as history, not as a finding target. These cases read the assets.

import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { describe, expect, it } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(here, '..', '..', '..', '..', '..', '..');
const SKILL_ROOT = resolve(REPO_ROOT, '.skilled', 'skills', 'system-deep-loop', 'deep-review');
const read = (path: string) => readFileSync(path, 'utf8');

const workflow = read(resolve(REPO_ROOT, '.skilled', 'commands', 'deep', 'assets', 'deep-review.yaml'));
const promptPack = read(resolve(SKILL_ROOT, 'assets', 'prompt-pack-iteration.md.tmpl'));
const skill = read(resolve(SKILL_ROOT, 'SKILL.md'));

function specFolderResolveRule(): string {
  const start = workflow.indexOf('      step_scope_discovery:');
  expect(start).toBeGreaterThanOrEqual(0);
  const ruleStart = workflow.indexOf('          spec-folder: |', start);
  const ruleEnd = workflow.indexOf('          skill: |', ruleStart);
  expect(ruleStart).toBeGreaterThan(start);
  return workflow.slice(ruleStart, ruleEnd);
}

describe('first-review describing-doc sweep', () => {
  const rule = specFolderResolveRule();

  it('seeds the sweep from what the packet docs name and searches an allowlisted doc surface', () => {
    expect(rule).toMatch(/describing-doc sweep/i);
    expect(rule).toMatch(/changed paths/);
    expect(rule).toMatch(/public symbols/);
    expect(rule).toMatch(/visible labels/);
    expect(rule).toMatch(/allowlist/i);
  });

  it('records each search term and candidate and runs on the first generation only', () => {
    expect(rule).toContain('scope-sweep.md');
    expect(rule).toMatch(/rereview-plan\.json/);
    expect(rule).toMatch(/generic term/i);
  });

  it('lets the skill boundary name the sweep as the one widening of scope', () => {
    expect(skill).toMatch(/widen scope beyond the declared target, apart from the first-review describing-doc sweep/);
  });
});

describe('round records are history', () => {
  it('tells every iteration not to file findings against a record of an earlier review round', () => {
    expect(promptPack).toMatch(/## ROUND RECORDS/);
    expect(promptPack).toMatch(/record of an earlier review round/);
    expect(promptPack).toMatch(/acceptance conditions and completion claims stay in scope/);
  });
});
