// ───────────────────────────────────────────────────────────────────
// MODULE: Decision Worklist Tests
// ───────────────────────────────────────────────────────────────────
// Runs the worklist script as a child process against throwaway trees. The
// script's whole job is a report over a tree, so each test builds the tree it
// needs and reads the printed lines: the order, the counts and the untouched
// tree are the contract, and a run that wrote a file would break the read-only
// promise the script makes.

import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

const CLI_ROOT = path.resolve(import.meta.dirname, '..');
const SCRIPT = path.join(CLI_ROOT, 'spec', 'decision-worklist.mjs');

const HEADER = '| ID | Decided | Why | Supersedes | Carried by |';
const roots: string[] = [];

/** A decision record whose operator-decisions table holds the given rows. */
function record(rows: string[], header = HEADER): string {
  return [
    '# Decision Record',
    '',
    '<!-- ANCHOR:operator-decisions -->',
    '## Operator Decisions',
    '',
    header,
    `|${header.split('|').slice(1, -1).map(() => '----').join('|')}|`,
    ...rows,
    '<!-- /ANCHOR:operator-decisions -->',
    '',
    '```text',
    '| Q999 | Inside a fence | Not stated. | None | gone.md |',
    '```',
    '',
  ].join('\n');
}

function row(id: string, carriedBy: string): string {
  return `| ${id} | A choice | Not stated. | None | ${carriedBy} |`;
}

/** A throwaway tree root holding the given files, with the `.git` entry the helper walks up to. */
function tree(files: Record<string, string>): string {
  const root = mkdtempSync(path.join(tmpdir(), 'worklist-'));
  roots.push(root);
  mkdirSync(path.join(root, '.git'), { recursive: true });
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    writeFileSync(path.join(root, name), text);
  }
  return root;
}

/**
 * Git settings that ignore the machine's own config, so a global excludes file
 * that happens to ignore a folder these tests use cannot change what is listed.
 */
function isolatedGitEnv(root: string): NodeJS.ProcessEnv {
  return { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1', XDG_CONFIG_HOME: root };
}

function run(root: string, args: string[]): { status: number | null; stdout: string; stderr: string } {
  const result = spawnSync(process.execPath, [SCRIPT, ...args], { cwd: root, encoding: 'utf8', env: isolatedGitEnv(root) });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr };
}

/** The printed lines, without the empty tail a trailing newline leaves. */
function lines(stdout: string): string[] {
  return stdout.replace(/\n$/, '').split('\n');
}

/** Every file under a folder, by relative path, with its content. */
function snapshot(folder: string, base = folder): Record<string, string> {
  const files: Record<string, string> = {};
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const full = path.join(folder, entry.name);
    if (entry.isDirectory()) {
      Object.assign(files, snapshot(full, base));
    } else if (entry.isFile()) {
      files[path.relative(base, full)] = readFileSync(full, 'utf8');
    }
  }
  return files;
}

afterEach(() => {
  while (roots.length > 0) rmSync(roots.pop() as string, { recursive: true, force: true });
});

describe('decision worklist', () => {
  it('lists open rows unlinked first, then unresolved, then no-referent', () => {
    const root = tree({
      'specs/a/001-one/decision-record.md': record([row('Q001', 'T001'), row('Q002', 'missing.md')]),
      'specs/a/001-one/tasks.md': '- [ ] T001 Do it\n',
      'specs/b/002-two/decision-record.md': record([
        row('Q001', 'Not linked to a requirement yet.'),
        row('Q002', 'pull request 99'),
      ]),
    });

    const { status, stdout } = run(root, ['specs']);
    const printed = lines(stdout);

    expect(status).toBe(0);
    expect(printed).toHaveLength(8);
    expect(printed.slice(0, 3).map((line) => line.split('\t').slice(0, 4))).toEqual([
      ['ROW', 'unlinked', 'specs/b/002-two', 'Q001'],
      ['ROW', 'unresolved', 'specs/a/001-one', 'Q002'],
      ['ROW', 'no-referent', 'specs/b/002-two', 'Q002'],
    ]);
    expect(printed.slice(3, 6)).toEqual([
      'COUNT\tunlinked\t1',
      'COUNT\tunresolved\t1',
      'COUNT\tno-referent\t1',
    ]);
    expect(printed[6]).toBe('CHECKED\t4\t2');
    expect(printed[7]?.startsWith('NOTE\t')).toBe(true);
    expect(printed[7]).toContain('--scan-orphans');
  });

  it('orders rows of one verdict in one packet by id number', () => {
    const marker = 'Not linked to a requirement yet.';
    const root = tree({ 'specs/a/001-one/decision-record.md': record([row('Q1000', marker), row('Q010', marker), row('Q002', marker), row('Q999', marker)]) });
    const ids = lines(run(root, ['specs']).stdout).filter((line) => line.startsWith('ROW')).map((line) => line.split('\t')[3]);
    expect(ids).toEqual(['Q002', 'Q010', 'Q999', 'Q1000']);
  });

  it('skips scratch folders and records without the anchor, and defaults to specs', () => {
    const root = tree({
      'specs/c/003-three/scratch/x/decision-record.md': record([row('Q001', 'Not linked to a requirement yet.')]),
      'specs/c/004-four/decision-record.md': '# Decision Record\n\nNo operator-decisions table here.\n',
    });

    const scoped = run(root, ['specs']);
    const defaulted = run(root, []);

    expect(scoped.status).toBe(0);
    expect(lines(scoped.stdout).filter((line) => line.startsWith('ROW\t'))).toEqual([]);
    expect(lines(scoped.stdout)).toContain('CHECKED\t0\t0');
    expect(defaulted.status).toBe(0);
    expect(defaulted.stdout).toBe(scoped.stdout);
  });

  it('lists tracked and untracked records but not a copy in a git-ignored folder', () => {
    const marker = 'Not linked to a requirement yet.';
    const root = tree({
      '.gitignore': 'copies/\n',
      'specs/a/001-tracked/decision-record.md': record([row('Q001', marker)]),
      'specs/a/002-untracked/decision-record.md': record([row('Q001', marker)]),
      'specs/a/copies/001-tracked/decision-record.md': record([row('Q001', marker)]),
    });
    rmSync(path.join(root, '.git'), { recursive: true, force: true });
    for (const args of [['init', '-q'], ['add', 'specs/a/001-tracked']]) {
      expect(spawnSync('git', ['-c', 'core.fsmonitor=false', ...args], { cwd: root, env: isolatedGitEnv(root) }).status).toBe(0);
    }

    const packets = lines(run(root, ['specs']).stdout)
      .filter((line) => line.startsWith('ROW\t'))
      .map((line) => line.split('\t')[2]);
    expect(packets).toEqual(['specs/a/001-tracked', 'specs/a/002-untracked']);
  });

  it('rejects bad arguments with exit 2', () => {
    const root = tree({});

    for (const args of [['--bogus'], ['specs', 'specs'], ['nope']]) {
      const { status, stderr } = run(root, args);
      expect(status).toBe(2);
      expect(stderr.startsWith('usage:')).toBe(true);
    }
  });

  it('writes nothing and reports zero counts when nothing is open', () => {
    const root = tree({
      'specs/d/005-five/decision-record.md': record([row('Q001', 'T001')]),
      'specs/d/005-five/tasks.md': '- [ ] T001 Do it\n',
    });

    const before = snapshot(root);
    const { status, stdout } = run(root, ['specs']);
    const after = snapshot(root);

    expect(status).toBe(0);
    expect(after).toEqual(before);
    const counts = lines(stdout).filter((line) => line.startsWith('COUNT\t'));
    expect(counts).toHaveLength(3);
    expect(counts.every((line) => line.endsWith('\t0'))).toBe(true);
  });
});
