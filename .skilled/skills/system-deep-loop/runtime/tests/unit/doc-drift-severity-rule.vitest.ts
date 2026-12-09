// ───────────────────────────────────────────────────────────────────
// MODULE: Documentation Drift Severity Rule
// ───────────────────────────────────────────────────────────────────

// The rule that descriptive doc drift is P2, while drift a real caller or
// reviewer acts on stays P1, is stated once in the shared review doctrine.
// The deep-review severity table and its iteration prompt point to it and
// carry the same two sides, so the three cannot drift apart unseen.

import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { describe, expect, it } from 'vitest';

const here = dirname(fileURLToPath(import.meta.url));
const SKILLS = resolve(here, '..', '..', '..', '..');
const read = (path: string) => readFileSync(resolve(SKILLS, path), 'utf8');

const core = read('sk-code/sk-code-review/references/review-core.md');
const skill = read('system-deep-loop/deep-review/SKILL.md');
const prompt = read('system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl');

function section(text: string, heading: string, next: RegExp): string {
  const start = text.indexOf(heading);
  expect(start, `${heading} is missing`).toBeGreaterThanOrEqual(0);
  const rest = text.slice(start + heading.length);
  const end = rest.search(next);
  return end === -1 ? rest : rest.slice(0, end);
}

describe('documentation drift severity', () => {
  it('states the rule once in the review doctrine severity section', () => {
    const severity = section(core, '## 2. SEVERITY DEFINITIONS', /\n## 3\./);
    const rule = section(severity, '### Documentation Drift', /\n### /);
    expect(rule).toMatch(/Descriptive drift is `P2`/);
    expect(rule).toMatch(/documented step/);
    expect(rule).toMatch(/accepted contract/);
    expect(rule).toMatch(/expected value/);
    expect(rule).toMatch(/stays `P1`/);
    expect(core.match(/### Documentation Drift/g)).toHaveLength(1);
  });

  it('keeps the deep-review severity table and the iteration prompt in sync with it', () => {
    for (const text of [skill, prompt]) {
      expect(text).toMatch(/Documentation drift/);
      expect(text).toMatch(/descriptive drift is P2/);
      expect(text).toMatch(/stays P1/);
      expect(text).toContain('review-core.md');
    }
  });
});
