// ───────────────────────────────────────────────────────────────────
// MODULE: Decision Carried By Rule Tests
// ───────────────────────────────────────────────────────────────────
// Runs the DECISION_CARRIED_BY helper and its shell rule against throwaway
// packet folders. The rule may warn but must never fail or error: old decision
// records carry many unlinked rows, and a strict run has to stay green on them.

import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { readDecisionRows, splitCells, UNLINKED_MARKER } from '../rules/check-decision-carried-by-helper.mjs';

const CLI_ROOT = path.resolve(import.meta.dirname, '..');
const RULE = path.join(CLI_ROOT, 'rules', 'check-decision-carried-by.sh');
const HELPER = path.join(CLI_ROOT, 'rules', 'check-decision-carried-by-helper.mjs');
const REGISTRY = path.join(CLI_ROOT, 'lib', 'validator-registry.json');
const SESSION_STOP_HOOK = path.resolve(CLI_ROOT, '..', 'hooks', 'claude', 'session-stop.ts');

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

/** A packet folder holding the given files, inside a fresh root. */
function packet(files: Record<string, string>, rel = 'packet'): { root: string; folder: string } {
  const root = mkdtempSync(path.join(tmpdir(), 'carried-by-'));
  roots.push(root);
  const folder = path.join(root, rel);
  mkdirSync(folder, { recursive: true });
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(folder, name)), { recursive: true });
    writeFileSync(path.join(folder, name), text);
  }
  return { root, folder };
}

function runRule(folder: string): { status: string; message: string; details: string[] } {
  const [status, message, ...details] = execFileSync('bash', ['-c',
    'source "$1"; run_check "$2" 1; printf "%s\\n%s\\n" "$RULE_STATUS" "$RULE_MESSAGE"; printf "%s\\n" ${RULE_DETAILS[@]+"${RULE_DETAILS[@]}"}',
    '_', RULE, folder], { encoding: 'utf8' }).replace(/\n$/, '').split('\n');
  // Every call checks the status, so no test can see a fail or error slip by.
  expect(['pass', 'warn']).toContain(status);
  return { status, message, details: details.filter((line) => line !== '') };
}

afterEach(() => {
  while (roots.length > 0) rmSync(roots.pop() as string, { recursive: true, force: true });
});

describe('DECISION_CARRIED_BY table reading', () => {
  it('keeps an escaped pipe inside its cell', () => {
    expect(splitCells('| Q001 | x | y | None | a \\| b |')).toEqual(['Q001', 'x', 'y', 'None', 'a | b']);
    const table = readDecisionRows(record([row('Q001', 'a \\| b')]));
    expect(table).toEqual({ status: 'ok', rows: [{ id: 'Q001', carriedBy: 'a | b' }] });
  });

  it('finds Carried by by its header when another column follows it', () => {
    const header = '| ID | Decided | Why | Supersedes | Carried by | Owner |';
    const table = readDecisionRows(record(['| Q001 | A choice | Not stated. | None | T001 | missing.md |'], header));
    expect(table).toEqual({ status: 'ok', rows: [{ id: 'Q001', carriedBy: 'T001' }] });
  });

  it('skips a Q row above the Carried by header instead of failing on it', () => {
    const text = ['<!-- ANCHOR:operator-decisions -->', row('Q001', 'T001'), HEADER, '|---|---|---|---|---|', row('Q002', 'spec.md'),
      '<!-- /ANCHOR:operator-decisions -->'].join('\n');
    expect(readDecisionRows(text)).toEqual({ status: 'ok', rows: [{ id: 'Q002', carriedBy: 'spec.md' }] });
    const noHeader = ['<!-- ANCHOR:operator-decisions -->', row('Q001', 'T001'), '<!-- /ANCHOR:operator-decisions -->'].join('\n');
    expect(readDecisionRows(noHeader)).toEqual({ status: 'skip', reason: 'the operator-decisions table has no Carried by column' });
  });

  it('keeps a decision row whose Decided cell reads ID', () => {
    const rows = [row('Q001', 'T001'), '| Q002 | ID | Not stated. | None | T002 |'];
    expect(readDecisionRows(record(rows))).toEqual({ status: 'ok', rows: [{ id: 'Q001', carriedBy: 'T001' }, { id: 'Q002', carriedBy: 'T002' }] });
  });

  it('stops reading Q rows at a later table header that has no Carried by column', () => {
    const text = ['<!-- ANCHOR:operator-decisions -->', HEADER, '|---|---|---|---|---|', row('Q001', 'T001'), '',
      '| ID | Date | Topic | Question | Options | Answer |', '|---|---|---|---|---|---|',
      '| Q001 | 2026-11-30 | Scope | Which one? | A; B | A |', '<!-- /ANCHOR:operator-decisions -->'].join('\n');
    expect(readDecisionRows(text)).toEqual({ status: 'ok', rows: [{ id: 'Q001', carriedBy: 'T001' }] });
  });

  it('does not read a Q row below a later table, even one with the decision table width', () => {
    // The decision-record writer keeps new decisions inside the Carried by
    // table, so a Q row below another table belongs to that table.
    const text = ['<!-- ANCHOR:operator-decisions -->', HEADER, '|---|---|---|---|---|', row('Q001', 'T001'), '',
      '| ID | Date | Topic | Question | Options | Answer |', '|---|---|---|---|---|---|',
      '| Q001 | 2026-11-30 | Scope | Which one? | A; B | A |', row('Q002', 'missing.md'),
      '<!-- /ANCHOR:operator-decisions -->'].join('\n');
    expect(readDecisionRows(text)).toEqual({ status: 'ok', rows: [{ id: 'Q001', carriedBy: 'T001' }] });
  });
});

describe('DECISION_CARRIED_BY shell rule', () => {
  it('does not apply without a record, an anchor or a Q row', () => {
    const none = runRule(packet({ 'spec.md': '# Spec\n' }).folder);
    expect(none).toEqual({ status: 'pass', message: 'Not applicable: no decision-record.md', details: [] });
    const noAnchor = runRule(packet({ 'decision-record.md': '# Decision Record\n\n## ADR-001\n' }).folder);
    expect(noAnchor.status).toBe('pass');
    expect(noAnchor.message.startsWith('Not applicable')).toBe(true);
    const noRows = runRule(packet({ 'decision-record.md': record([]) }).folder);
    expect(noRows.message).toBe('Not applicable: the operator-decisions table has no Q rows');
  });

  it('warns on the unlinked marker and names the row', () => {
    const result = runRule(packet({ 'decision-record.md': record([row('Q001', 'Not linked to a requirement yet.')]) }).folder);
    expect(result.status).toBe('warn');
    expect(result.details).toHaveLength(1);
    expect(result.details[0]).toContain('Q001');
    expect(result.details[0]).toContain('unlinked');
  });

  it('resolves a task id only when tasks.md has a task line for it', () => {
    const files = { 'decision-record.md': record([row('Q001', 'Carried by T004.')]) };
    expect(runRule(packet({ ...files, 'tasks.md': '- [ ] T004 Build it\n' }).folder).status).toBe('pass');
    expect(runRule(packet({ ...files, 'tasks.md': '- [B] T004 Blocked\n' }).folder).status).toBe('pass');
    const prose = runRule(packet({ ...files, 'tasks.md': 'T004 is mentioned in prose only.\n' }).folder);
    expect(prose.status).toBe('warn');
    expect(prose.details[0]).toContain('Q001');
    expect(prose.details[0]).toContain('T004');
  });

  it('resolves a doc path after cutting an anchor or line, against the packet or the repository root', () => {
    const anchored = packet({
      'decision-record.md': record([row('Q001', '`plan.md::phases`'), row('Q002', 'spec.md:12'), row('Q003', 'docs/guide.md#setup')]),
      'plan.md': '# Plan\n',
      'spec.md': '# Spec\n',
    }, 'specs/demo/001-packet');
    mkdirSync(path.join(anchored.root, '.git'));
    mkdirSync(path.join(anchored.root, 'docs'));
    writeFileSync(path.join(anchored.root, 'docs', 'guide.md'), '# Guide\n');
    expect(runRule(anchored.folder)).toMatchObject({ status: 'pass', details: [] });

    const missing = runRule(packet({ 'decision-record.md': record([row('Q001', 'missing.md')]) }).folder);
    expect(missing.status).toBe('warn');
    expect(missing.details[0]).toContain('missing.md');
  });

  it('warns when a cell names no task id, requirement id or path', () => {
    const result = runRule(packet({ 'decision-record.md': record([row('Q001', 'pull request 99')]) }).folder);
    expect(result.status).toBe('warn');
    expect(result.details[0]).toContain('Q001');
    expect(result.details[0]).toContain('no-referent');
  });

  it('resolves a requirement id in its home doc', () => {
    const files = { 'decision-record.md': record([row('Q001', 'REQ-002')]) };
    expect(runRule(packet({ ...files, 'spec.md': '| REQ-002 | A requirement | It holds |\n' }).folder).status).toBe('pass');
    const absent = runRule(packet({ ...files, 'spec.md': '| REQ-001 | Another requirement | It holds |\n' }).folder);
    expect(absent.status).toBe('warn');
    expect(absent.details[0]).toContain('REQ-002');
  });

  it('resolves an AC id in acceptance-criteria.md and an ADR id in decision-record.md', () => {
    const adrRecord = `${record([row('Q001', 'AC-003 and ADR-001')])}\n## ADR-001: Keep the cache\n`;
    const files = { 'decision-record.md': adrRecord };
    expect(runRule(packet({ ...files, 'acceptance-criteria.md': '| AC-003 | It holds | Met |\n' }).folder).status).toBe('pass');
    const noAc = runRule(packet({ ...files, 'acceptance-criteria.md': '| AC-001 | Another | Met |\n' }).folder);
    expect(noAc.status).toBe('warn');
    expect(noAc.details[0]).toContain('AC-003');
    const noAdr = runRule(packet({
      'decision-record.md': record([row('Q001', 'ADR-002')]),
    }).folder);
    expect(noAdr.details[0]).toContain('ADR-002');
  });

  it('resolves an id in a direct phase child when the parent docs lack it', () => {
    const parent = packet({
      'decision-record.md': record([row('Q001', 'T001')]),
      'spec.md': '# Parent\n',
      '001-child/spec.md': '# Child\n',
      '001-child/tasks.md': '- [x] T001 Done in the child\n',
    });
    expect(runRule(parent.folder).status).toBe('pass');
  });

  it('warns, never errors, when the helper cannot read the packet', () => {
    const result = runRule(path.join(tmpdir(), 'carried-by-no-such-folder'));
    expect(result.status).toBe('warn');
    expect(result.message).toBe('Carried by check skipped: the helper could not read the packet');
  });

  it('shows at most 10 details and names how many more and the worklist command', () => {
    const marker = 'Not linked to a requirement yet.';
    const rows = Array.from({ length: 12 }, (_unused, index) => row(`Q${String(index + 1).padStart(3, '0')}`, marker));
    const result = runRule(packet({ 'decision-record.md': record(rows) }).folder);
    expect(result.message.startsWith('12 of 12')).toBe(true);
    expect(result.details).toHaveLength(11);
    expect(result.details[9]).toContain('Q010');
    expect(result.details[10]).toContain('2 more');
    expect(result.details[10]).toContain('decision-worklist.mjs');
  });

  it('keeps the rule at warn severity in the registry', () => {
    const registry = JSON.parse(readFileSync(REGISTRY, 'utf8')) as Array<{ rule_id: string; severity: string; script_path: string }>;
    expect(registry.find((item) => item.rule_id === 'DECISION_CARRIED_BY'))
      .toMatchObject({ severity: 'warn', script_path: 'rules/check-decision-carried-by.sh' });
  });
});

interface CellCase {
  name: string;
  cell: (root: string) => string;
  files?: Record<string, string>;
  rel?: string;
  setup?: (root: string, folder: string) => void;
  status: 'pass' | 'warn';
  detail?: string;
}

const TASKS_1_TO_3 = '- [ ] T001 One\n- [ ] T002 Two\n- [ ] T003 Three\n';

const CELL_CASES: CellCase[] = [
  { name: 'a task range joined by a hyphen', cell: () => 'T001-T003', files: { 'tasks.md': TASKS_1_TO_3 }, status: 'pass' },
  { name: 'two task ids joined by a slash', cell: () => 'T001/T002', files: { 'tasks.md': TASKS_1_TO_3 }, status: 'pass' },
  { name: 'a joined range whose far end is missing', cell: () => 'T001-T009', files: { 'tasks.md': TASKS_1_TO_3 }, status: 'warn', detail: 'unresolved: T009' },
  { name: 'a slash word in prose beside a task that resolves', cell: () => 'T001 (read/write split), and/or T002', files: { 'tasks.md': TASKS_1_TO_3 }, status: 'pass' },
  { name: 'a slash word alone', cell: () => 'N/A', status: 'warn', detail: 'no-referent' },
  { name: 'a slash path whose first segment exists', cell: () => 'scratch/gone', files: { 'scratch/kept.md': '# Kept\n' }, status: 'warn', detail: 'unresolved: scratch/gone' },
  { name: 'an SC id in spec.md', cell: () => 'SC-001', files: { 'spec.md': '| SC-001 | It holds |\n' }, status: 'pass' },
  { name: 'a requirement in the bold-list form', cell: () => 'REQ-004', files: { 'spec.md': '- **REQ-004** It holds.\n' }, status: 'pass' },
  {
    name: 'an ADR id found by its anchor',
    cell: () => 'ADR-002',
    setup: (_root, folder) => writeFileSync(path.join(folder, 'decision-record.md'),
      `${record([row('Q001', 'ADR-002')])}\n<!-- ANCHOR:adr-002 -->\nThe decision.\n`),
    status: 'pass',
  },
  { name: 'an absolute path', cell: (root) => path.join(root, 'outside.md'), setup: (root) => writeFileSync(path.join(root, 'outside.md'), '# Out\n'), status: 'pass' },
  { name: 'a URL', cell: () => 'https://example.com/guide.md', status: 'warn', detail: 'no-referent' },
  {
    name: 'a repository-root path when .git is a file, as in a linked worktree',
    cell: () => 'docs/guide.md',
    rel: 'specs/demo/001-packet',
    setup: (root) => {
      writeFileSync(path.join(root, '.git'), 'gitdir: /elsewhere\n');
      mkdirSync(path.join(root, 'docs'));
      writeFileSync(path.join(root, 'docs', 'guide.md'), '# Guide\n');
    },
    status: 'pass',
  },
  {
    name: 'a phase parent whose children lack the id',
    cell: () => 'T005',
    files: { 'spec.md': '# Parent\n', '001-child/spec.md': '# Child\n', '001-child/tasks.md': '- [ ] T001 Only\n' },
    status: 'warn',
    detail: 'unresolved: T005',
  },
  {
    name: 'a phase parent citing a doc that lives in a child',
    cell: () => 'plan.md',
    files: { 'spec.md': '# Parent\n', '001-child/spec.md': '# Child\n', '001-child/plan.md': '# Plan\n' },
    status: 'pass',
  },
  {
    name: 'a child folder named by its bare slug',
    cell: () => '001-child',
    files: { 'spec.md': '# Parent\n', '001-child/spec.md': '# Child\n' },
    status: 'pass',
  },
  { name: 'an ADR heading in plan.md', cell: () => 'ADR-003', files: { 'plan.md': '## ADR-003: Keep the cache\n' }, status: 'pass' },
  { name: 'an ADR in the bold-list form in plan.md', cell: () => 'ADR-005', files: { 'plan.md': '- **ADR-005** Keep the cache.\n' }, status: 'pass' },
  {
    name: 'an ADR in a table row of decision-record.md',
    cell: () => 'ADR-004',
    setup: (_root, folder) => writeFileSync(path.join(folder, 'decision-record.md'),
      `${record([row('Q001', 'ADR-004')])}\n| ADR-004 | Keep the cache | Accepted |\n`),
    status: 'pass',
  },
  { name: 'an ADR named only in plan.md prose', cell: () => 'ADR-006', files: { 'plan.md': 'See ADR-006 later.\n' }, status: 'warn', detail: 'unresolved: ADR-006' },
  {
    name: 'a sibling folder named by its bare slug',
    cell: () => '002-sibling',
    rel: 'specs/demo/001-packet',
    setup: (root) => mkdirSync(path.join(root, 'specs', 'demo', '002-sibling')),
    status: 'pass',
  },
];

describe('DECISION_CARRIED_BY cell forms', () => {
  it.each(CELL_CASES)('$name', (testCase) => {
    const { root, folder } = packet({ 'decision-record.md': record([row('Q001', 'placeholder')]), ...testCase.files }, testCase.rel);
    writeFileSync(path.join(folder, 'decision-record.md'), record([row('Q001', testCase.cell(root))]));
    testCase.setup?.(root, folder);
    const result = runRule(folder);
    expect(result.status).toBe(testCase.status);
    if (testCase.detail) expect(result.details[0]).toContain(testCase.detail);
  });

  it('skips a table without a Carried by column through the wrapper', () => {
    const header = '| ID | Decided | Why | Supersedes |';
    const result = runRule(packet({ 'decision-record.md': record(['| Q001 | A choice | Not stated. | None |'], header) }).folder);
    expect(result).toEqual({ status: 'pass', message: 'Not applicable: the operator-decisions table has no Carried by column', details: [] });
  });

  it('matches the unlinked marker the session-stop hook writes', () => {
    expect(readFileSync(SESSION_STOP_HOOK, 'utf8')).toContain(`'${UNLINKED_MARKER}'`);
  });
});

/** Runs git in a throwaway repository with no user config, hooks, signing or monitor. */
function git(root: string, ...args: string[]): string {
  return execFileSync('git', ['-c', 'core.fsmonitor=false', '-c', 'core.hooksPath=/dev/null', '-c', 'commit.gpgsign=false',
    '-c', 'user.name=Test', '-c', 'user.email=test@example.com', ...args], { cwd: root, encoding: 'utf8' }).trim();
}

/** Commits everything under root as one commit and returns its hash. */
function commitAll(root: string, message: string): string {
  git(root, 'init', '-q');
  git(root, 'add', '-A');
  git(root, 'commit', '-q', '-m', message);
  return git(root, 'rev-parse', 'HEAD');
}

describe('DECISION_CARRIED_BY referents backed by git', () => {
  it('resolves PR #N and #N only when a local merge commit names that pull request', () => {
    const { root, folder } = packet({ 'decision-record.md': record([row('Q001', 'PR #42, merged'), row('Q002', '#42'), row('Q003', 'PR #43')]) });
    commitAll(root, 'Merge pull request #42 from someone/branch');
    const result = runRule(folder);
    expect(result.details).toEqual([expect.stringContaining('Q003 unresolved: #43')]);
  });

  it('resolves a commit hash in the object store and leaves an unknown hex word as prose', () => {
    const { root, folder } = packet({ 'spec.md': '# Spec\n' });
    const head = commitAll(root, 'First commit');
    writeFileSync(path.join(folder, 'decision-record.md'), record([row('Q001', `merged as ${head.slice(0, 11)}`), row('Q002', 'merged as abc1234')]));
    const result = runRule(folder);
    expect(result.details).toEqual([expect.stringContaining('Q002 no-referent')]);
  });

  it('resolves a bare file name or a path suffix that matches exactly one tracked file', () => {
    const { root, folder } = packet({
      'decision-record.md': record([row('Q001', 'unique-tool.mjs'), row('Q002', 'deep/unique-tool.mjs'), row('Q003', 'twin.md')]),
    });
    for (const name of ['tools/deep/unique-tool.mjs', 'a/twin.md', 'b/twin.md']) {
      mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
      writeFileSync(path.join(root, name), '// tracked\n');
    }
    commitAll(root, 'Tracked files');
    const result = runRule(folder);
    expect(result.details).toEqual([expect.stringContaining('Q003 unresolved: twin.md')]);
  });
});

describe('DECISION_CARRIED_BY helper output', () => {
  it('prints one ROW line per decision and a final CHECKED count, ignoring fenced rows', () => {
    const { folder } = packet({
      'decision-record.md': record([row('Q001', 'Not linked to a requirement yet.'), row('Q002', 'spec.md')]),
      'spec.md': '# Spec\n',
    });
    const lines = execFileSync('node', [HELPER, folder], { encoding: 'utf8' }).trimEnd().split('\n');
    expect(lines).toEqual([
      'ROW\tQ001\tunlinked\tNot linked to a requirement yet.',
      'ROW\tQ002\tresolved\tspec.md',
      'CHECKED\t2',
    ]);
  });
});
