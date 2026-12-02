// ───────────────────────────────────────────────────────────────────
// MODULE: Suite Shape Tests
// ───────────────────────────────────────────────────────────────────
//
// The suite runs as two projects so the files that start processes never
// take every core. This file holds the split to a partition: every suite
// file belongs to exactly one project, and the process project never gets
// more workers than the light one.

import { readdirSync, readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import config from '../vitest.config.js';

type ProjectTest = {
  name?: string;
  maxWorkers?: number | string;
  include?: string[];
  exclude?: string[];
  sequence?: { groupOrder?: number };
};

type Project = { extends?: string | true; test?: ProjectTest };

const PROJECTS = (config.test?.projects ?? []) as unknown as Project[];

function project(name: string): ProjectTest {
  const found = PROJECTS.map((entry) => entry.test).find((entry) => entry?.name === name);
  if (found === undefined) throw new Error(`no ${name} project`);
  return found;
}

/** A glob to a regular expression, enough for the patterns this config uses. */
function glob(pattern: string): RegExp {
  const source = pattern
    .replace(/[.+^${}()|[\]\\]/g, '\\$&')
    .replace(/\*\*\//g, '(?:.*/)?')
    .replace(/\*\*/g, '.*')
    .replace(/\*/g, '[^/]*');
  return new RegExp(`^${source}$`);
}

function matched(entry: ProjectTest, file: string): boolean {
  const included = (entry.include ?? []).some((pattern) => glob(pattern).test(file));
  const excluded = (entry.exclude ?? []).some((pattern) => glob(pattern).test(file));
  return included && !excluded;
}

describe('PF-02 suite shape', () => {
  it('gives both projects a numeric worker cap', () => {
    expect(PROJECTS).toHaveLength(2);
    for (const entry of PROJECTS) expect(typeof entry.test?.maxWorkers).toBe('number');
  });

  it('gives the process project the lower cap or an equal one', () => {
    expect(Number(project('process').maxWorkers)).toBeLessThanOrEqual(Number(project('light').maxWorkers));
  });

  it('runs the light project first and the process project after it', () => {
    expect(project('light').sequence?.groupOrder).toBe(0);
    expect(project('process').sequence?.groupOrder).toBe(1);
  });

  it('puts every suite file in exactly one project', () => {
    const files = readdirSync('tests')
      .filter((name) => name.endsWith('.vitest.ts'))
      .map((name) => `tests/${name}`);
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) {
      const owners = PROJECTS.map((entry) => entry.test).filter((entry) => entry !== undefined && matched(entry, file));
      expect(owners, file).toHaveLength(1);
    }
  });
});

describe('PF-11 runner suite split', () => {
  const RUNNER_FILES = readdirSync('tests').filter((name) => /^runner.*\.vitest\.ts$/.test(name));

  it('keeps every runner suite file under a thousand lines', () => {
    expect(RUNNER_FILES.length).toBeGreaterThan(1);
    for (const name of RUNNER_FILES) {
      const lines = readFileSync(`tests/${name}`, 'utf8').split('\n').length;
      expect(lines, name).toBeLessThan(1000);
    }
  });

  it('leaves the grant, parking and context describes out of the runner suite', () => {
    const text = readFileSync('tests/runner.vitest.ts', 'utf8');
    for (const title of ['IO-31', 'needs-you decisions', 'memory in a run']) {
      expect(text, title).not.toContain(`describe('${title}`);
    }
  });
});
