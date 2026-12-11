#!/usr/bin/env node
// ───────────────────────────────────────────────────────────────────
// MODULE: Citation Drift Scan Tests
// ───────────────────────────────────────────────────────────────────
// Fixture repositories in the OS temp directory; no test reaches a network or
// a model backend.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';

import { buildCensus, corpusDocs, deriveRedirects, extractCitations, headCommit, listTrackedFiles, loadRedirects, main, resolveCitation } from '../../shared/scripts/cite-drift-scan.mjs';

const ALPHA_DOC = '.skilled/skills/alpha-skill/SKILL.md';
const ALPHA_SKILL_ROOT = '.skilled/skills/alpha-skill';

// A fixture must not inherit the caller's git redirectors.
function cleanEnv() {
  const env = { ...process.env };
  for (const key of [
    'GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR', 'GIT_INDEX_FILE', 'GIT_OBJECT_DIRECTORY',
    'GIT_ALTERNATE_OBJECT_DIRECTORIES', 'GIT_NAMESPACE', 'GIT_CEILING_DIRECTORIES',
  ]) {
    delete env[key];
  }
  return env;
}

// The caller's global excludes, attributes and hooks must not shape a fixture.
const GIT_CONFIG = [
  '-c', 'user.email=fixture@example.com',
  '-c', 'user.name=fixture',
  '-c', 'commit.gpgsign=false',
  '-c', 'core.hooksPath=/dev/null',
  '-c', 'core.excludesFile=/dev/null',
  '-c', 'core.attributesFile=/dev/null',
];

const runGit = (root, ...args) =>
  execFileSync('git', ['-C', root, ...GIT_CONFIG, ...args], {
    env: cleanEnv(),
    stdio: 'pipe',
    maxBuffer: 268435456,
  });

// Ten numbered lines: a cited line fits and a line past the end does not.
const TEN_LINES = Array.from({ length: 10 }, (_, index) => `line ${index + 1}\n`).join('');

/**
 * Fixture repository: two skill folders, their committed documents and targets,
 * a live-window citation in the alpha skill document, and one optional dead or
 * refused citation line ahead of it.
 * Each option selects one dead or refused case.
 * @param {{ deadMissing?: boolean, deadPastEnd?: boolean, dotEnv?: boolean, refusedUntracked?: boolean }} [options]
 */
const makeFixture = ({ deadMissing = false, deadPastEnd = false, dotEnv = false, refusedUntracked = false } = {}) => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cite-drift-test-'));
  const alphaLines = ['# Alpha skill'];
  if (deadMissing) alphaLines.push('The tracked target `gone/target.ts:1` is absent from the worktree.');
  if (deadPastEnd) alphaLines.push('A line past the end: `src/inside.ts:999`.');
  if (dotEnv) alphaLines.push('A credential path `config/.env.md:1` is never opened.');
  if (refusedUntracked) alphaLines.push('An untracked path `src/untracked.ts:1` is not in the index.');
  alphaLines.push('The live window `src/inside.ts:3` still holds.');
  alphaLines.push('Example:', '```', 'Fenced `src/inside.ts:1` is not prose.', '```');

  const files = {
    [ALPHA_DOC]: `${alphaLines.join('\n')}\n`,
    '.skilled/skills/beta-skill/SKILL.md': '# Beta skill\nAnother shared document.\n',
    '.skilled/skills/alpha-skill/docs/note.md': 'The note sits beside its target.\n',
    '.skilled/skills/alpha-skill/docs/src/dup.ts': 'export const beside = 1;\n',
    '.skilled/skills/alpha-skill/gone/target.ts': 'export const gone = 1;\n',
    'src/dup.ts': 'export const root = 1;\n',
    'src/inside.ts': TEN_LINES,
    'a/amb.ts': 'export const a = 1;\n',
    'b/amb.ts': 'export const b = 1;\n',
  };
  for (const [rel, text] of Object.entries(files)) {
    const full = path.join(root, rel);
    fs.mkdirSync(path.dirname(full), { recursive: true });
    fs.writeFileSync(full, text);
  }

  runGit(root, 'init', '-q');
  runGit(root, 'add', '-A');
  runGit(root, 'commit', '-q', '-m', 'fixture');
  return { root };
};

const cleanup = (root) => fs.rmSync(root, { recursive: true, force: true });

// The first citation of the committed alpha skill document.
const alphaCitation = (root) =>
  extractCitations(fs.readFileSync(path.join(root, ALPHA_DOC), 'utf8'), ALPHA_DOC)[0];

const runMain = async (repoRoot) => {
  const lines = [];
  const errors = [];
  const code = await main([], { repoRoot, out: (line) => lines.push(line), err: (line) => errors.push(line) });
  return { code, lines, errors };
};

test('extract prose', () => {
  const citations = extractCitations('The window at `src/a.ts:12` is claimed live.\n', 'docs/note.md');
  assert.deepEqual(citations, [{
    doc: 'docs/note.md',
    line: 1,
    sentence: 'The window at `src/a.ts:12` is claimed live.',
    claim: 'The window at `src/a.ts:12` is claimed live.',
    target: 'src/a.ts',
    targetLine: 12,
    targetLineEnd: null,
    lead: '',
  }]);
});

test('extract enclosing paragraph claim', () => {
  const text = [
    'The implementation keeps the result stable.',
    'The cited window at `src/a.ts:12` supports that statement.',
    'The next line adds its boundary.',
    '',
    'A separate paragraph follows.',
  ].join('\n');
  const [citation] = extractCitations(text, 'docs/note.md');
  assert.equal(citation.sentence, 'The cited window at `src/a.ts:12` supports that statement.');
  assert.equal(citation.claim, [
    'The implementation keeps the result stable.',
    'The cited window at `src/a.ts:12` supports that statement.',
    'The next line adds its boundary.',
  ].join('\n'));
});

test('extract fenced skip', () => {
  const prose = 'The window at `src/a.ts:12` is claimed live.';
  assert.deepEqual(extractCitations(`\`\`\`\n${prose}\n\`\`\`\n`, 'docs/note.md'), []);
  assert.deepEqual(extractCitations(`~~~\n${prose}\n~~~\n`, 'docs/note.md'), []);
});

test('resolve order', () => {
  const { root } = makeFixture();
  try {
    const tracked = listTrackedFiles(root);
    const citation = {
      doc: `${ALPHA_SKILL_ROOT}/docs/note.md`,
      line: 1,
      sentence: 'The note sits beside its target.',
      target: 'src/dup.ts',
      targetLine: 1,
      targetLineEnd: null,
    };
    const resolved = resolveCitation(citation, { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'in_range');
    assert.equal(resolved.path, `${ALPHA_SKILL_ROOT}/docs/src/dup.ts`);
  } finally {
    cleanup(root);
  }
});

test('resolve ambiguous basename', () => {
  const { root } = makeFixture();
  try {
    const tracked = listTrackedFiles(root);
    const citation = {
      doc: `${ALPHA_SKILL_ROOT}/docs/note.md`,
      line: 1,
      sentence: 'One of two files shares the name.',
      target: 'amb.ts',
      targetLine: 1,
      targetLineEnd: null,
    };
    const resolved = resolveCitation(citation, { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'ambiguous');
    assert.equal(resolved.path, null);
  } finally {
    cleanup(root);
  }
});

test('resolve unresolved', () => {
  const { root } = makeFixture();
  try {
    const tracked = listTrackedFiles(root);
    const citation = {
      doc: `${ALPHA_SKILL_ROOT}/docs/note.md`,
      line: 1,
      sentence: 'No candidate holds this path.',
      target: 'nowhere/missing.ts',
      targetLine: 1,
      targetLineEnd: null,
    };
    const resolved = resolveCitation(citation, { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'unresolved');
    assert.equal(resolved.path, null);
  } finally {
    cleanup(root);
  }
});

test('resolve skill runtime and scripts bases', () => {
  const { root } = makeFixture();
  try {
    commitFiles(root, {
      [`${ALPHA_SKILL_ROOT}/runtime/schemas/tool.ts`]: TEN_LINES,
      [`${ALPHA_SKILL_ROOT}/scripts/lib/run.mjs`]: TEN_LINES,
    });
    const tracked = listTrackedFiles(root);
    const cite = (target) => resolveCitation(
      { doc: `${ALPHA_SKILL_ROOT}/feature-catalog/area/leaf.md`, line: 1, sentence: '', target, targetLine: 3, targetLineEnd: null },
      { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT },
    );
    assert.deepEqual(cite('schemas/tool.ts'), { status: 'in_range', path: `${ALPHA_SKILL_ROOT}/runtime/schemas/tool.ts`, endLine: 3 });
    assert.deepEqual(cite('lib/run.mjs'), { status: 'in_range', path: `${ALPHA_SKILL_ROOT}/scripts/lib/run.mjs`, endLine: 3 });
  } finally {
    cleanup(root);
  }
});

test('resolve spaced path', () => {
  const { root } = makeFixture();
  try {
    commitFiles(root, { 'RELEASE NOTES.md': '# Notes\n\nThe note text.\n' });
    const tracked = listTrackedFiles(root);
    const [citation] = extractCitations('The notes in `RELEASE NOTES.md:2` apply.\n', ALPHA_DOC);
    assert.equal(citation.lead, 'RELEASE');
    assert.deepEqual(
      resolveCitation(citation, { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT }),
      { status: 'in_range', path: 'RELEASE NOTES.md', endLine: 2 },
    );
  } finally {
    cleanup(root);
  }
});

test('resolve spaced prose stays prose', () => {
  const { root } = makeFixture();
  try {
    const [citation] = extractCitations('For the rules, see the RULES.md:3 entry.\n', ALPHA_DOC);
    assert.equal(citation.lead, 'see the');
    assert.deepEqual(
      resolveCitation(citation, { tracked: listTrackedFiles(root), repoRoot: root, skillRoot: ALPHA_SKILL_ROOT }),
      { status: 'unresolved', path: null, endLine: null },
    );
    commitFiles(root, { 'RULES.md': '# Rules\n\nThe rule text.\n' });
    assert.deepEqual(
      resolveCitation(citation, { tracked: listTrackedFiles(root), repoRoot: root, skillRoot: ALPHA_SKILL_ROOT }),
      { status: 'in_range', path: 'RULES.md', endLine: 3 },
    );
  } finally {
    cleanup(root);
  }
});

// Adds committed files to a fixture so one test can extend the shared tree.
const commitFiles = (root, files) => {
  for (const [rel, text] of Object.entries(files)) {
    const full = path.join(root, rel);
    fs.mkdirSync(path.dirname(full), { recursive: true });
    fs.writeFileSync(full, text);
  }
  runGit(root, 'add', '-A');
  runGit(root, 'commit', '-q', '-m', 'extra');
};

// A census run with an explicit redirect table, so the shipped one cannot shape a fixture.
const runCensus = async (repoRoot, argv = [], deps = {}) => {
  const lines = [];
  const errors = [];
  const code = await main(argv, {
    repoRoot,
    out: (line) => lines.push(line),
    err: (line) => errors.push(line),
    redirects: [],
    ...deps,
  });
  return { code, lines, errors, totalLine: lines.find((line) => line.startsWith('citations=')) };
};

const ZERO_MOVES = 'moved_in_range=0 moved_past_end=0 basename_only=0';

test('basename only', async () => {
  const { root } = makeFixture();
  try {
    commitFiles(root, {
      'deep/nested/lonely.ts': TEN_LINES,
      '.skilled/skills/beta-skill/guide.md': 'Only the basename of `lonely.ts:3` matches.\n',
    });
    const tracked = listTrackedFiles(root);
    const citation = {
      doc: `${ALPHA_SKILL_ROOT}/docs/note.md`,
      line: 1,
      sentence: 'Only the basename matches.',
      target: 'lonely.ts',
      targetLine: 3,
      targetLineEnd: null,
    };
    // The line fits the matched file, yet a guessed path is never in range.
    assert.deepEqual(
      resolveCitation(citation, { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT }),
      { status: 'basename_only', path: 'deep/nested/lonely.ts', endLine: 3 },
    );
    const run = await runCensus(root);
    assert.equal(run.code, 0);
    assert.ok(run.lines.includes('skill beta-skill: citations=1 in_range=0 past_end=0 moved_in_range=0 moved_past_end=0 basename_only=1 ambiguous=0 unresolved=0 dead=0'));
    assert.match(run.totalLine, /^citations=2 in_range=1 past_end=0 moved_in_range=0 moved_past_end=0 basename_only=1 /);
  } finally {
    cleanup(root);
  }
});

test('moved via redirect rule', async () => {
  const { root } = makeFixture();
  try {
    commitFiles(root, {
      '.skilled/skills/beta-skill/moved.md': 'Renamed `old-src/inside.ts:3` and `old-src/inside.ts:999`.\n',
    });
    const tracked = listTrackedFiles(root);
    const redirects = [{ from: 'old-src/', to: 'src/' }];
    const cite = (target, targetLine) => resolveCitation(
      { doc: ALPHA_DOC, line: 1, sentence: '', target, targetLine, targetLineEnd: null },
      { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT, redirects },
    );
    assert.deepEqual(cite('old-src/inside.ts', 3), { status: 'moved_in_range', path: 'src/inside.ts', endLine: 3 });
    assert.deepEqual(cite('old-src/inside.ts', 999), { status: 'moved_past_end', path: 'src/inside.ts', endLine: 999 });
    // A path renamed in two stages follows both rules to the tracked file.
    const chained = resolveCitation(
      { doc: ALPHA_DOC, line: 1, sentence: '', target: 'older/inside.ts', targetLine: 3, targetLineEnd: null },
      { tracked, repoRoot: root, redirects: [{ from: 'older/', to: 'old-src/' }, ...redirects] },
    );
    assert.equal(chained.status, 'moved_in_range');

    const run = await runCensus(root, [], { redirects });
    assert.equal(run.code, 0);
    assert.match(run.totalLine, /^citations=3 in_range=1 past_end=0 moved_in_range=1 moved_past_end=1 basename_only=0 ambiguous=0 unresolved=0 refused=0 dead=0 /);
    assert.deepEqual(run.lines.filter((line) => line.startsWith('cite dead: ')), []);
    // The moved listing is opt-in and names the new path; the default run prints none.
    assert.deepEqual(run.lines.filter((line) => line.startsWith('cite moved: ')), []);
    const listed = await runCensus(root, ['--moved'], { redirects });
    assert.deepEqual(listed.lines.filter((line) => line.startsWith('cite moved: ')), [
      'cite moved: skills .skilled/skills/beta-skill/moved.md:1 -> old-src/inside.ts:3 now src/inside.ts (moved_in_range)',
      'cite moved: skills .skilled/skills/beta-skill/moved.md:1 -> old-src/inside.ts:999 now src/inside.ts (moved_past_end)',
    ]);
    // Without the rule the same citations only match by basename: redirects come first.
    const bare = await runCensus(root);
    assert.match(bare.totalLine, / moved_in_range=0 moved_past_end=0 basename_only=2 /);
  } finally {
    cleanup(root);
  }
});

test('gone stays gone', async () => {
  const { root } = makeFixture({ deadMissing: true });
  try {
    commitFiles(root, {
      'elsewhere/target.ts': TEN_LINES,
      '.skilled/skills/beta-skill/removed.md': 'A deleted file `removed/never.ts:1` was never renamed.\n',
    });
    fs.rmSync(path.join(root, `${ALPHA_SKILL_ROOT}/gone/target.ts`));
    const tracked = listTrackedFiles(root);
    // Each rule would land on a different path; neither may rescue a gone target.
    const redirects = [
      { from: `${ALPHA_SKILL_ROOT}/gone/`, to: 'elsewhere/' },
      { from: 'removed/', to: 'src/' },
    ];
    const resolved = resolveCitation(alphaCitation(root), { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT, redirects });
    assert.equal(resolved.status, 'missing');
    const run = await runCensus(root, [], { redirects });
    assert.equal(run.code, 0);
    assert.deepEqual(run.lines.filter((line) => line.startsWith('cite dead: ')), [
      `cite dead: ${ALPHA_DOC}:2 -> gone/target.ts:1`,
    ]);
    assert.match(run.totalLine, new RegExp(` ${ZERO_MOVES} ambiguous=0 unresolved=1 refused=0 dead=1 `));
  } finally {
    cleanup(root);
  }
});

test('corpus filter', async () => {
  const { root } = makeFixture();
  try {
    commitFiles(root, {
      'specs/track-a/001-live/spec.md': 'Live `src/inside.ts:3` holds.\n',
      'specs/track-a/z_archive/002-old/spec.md': 'Archived `src/inside.ts:4` is skipped.\n',
      'specs/z_archive/old.md': 'Archived `src/inside.ts:5` is skipped.\n',
      'specs/track-b/plan.md': 'Past `src/inside.ts:999` is dead.\n',
    });
    const commit = headCommit(root).slice(0, 12);
    const tracked = listTrackedFiles(root);
    assert.deepEqual(corpusDocs(tracked, 'specs').map((entry) => entry.doc), [
      'specs/track-a/001-live/spec.md',
      'specs/track-b/plan.md',
    ]);

    const specs = await runCensus(root, ['--corpus', 'specs']);
    assert.equal(specs.code, 0);
    assert.deepEqual(specs.lines.filter((line) => /^(skill|track|family) /.test(line)), [
      `track track-a: citations=1 in_range=1 past_end=0 ${ZERO_MOVES} ambiguous=0 unresolved=0 dead=0`,
      `track track-b: citations=1 in_range=0 past_end=1 ${ZERO_MOVES} ambiguous=0 unresolved=0 dead=1`,
      `family specs: citations=2 in_range=1 past_end=1 ${ZERO_MOVES} ambiguous=0 unresolved=0 refused=0 dead=1`,
    ]);
    assert.equal(specs.totalLine, `citations=2 in_range=1 past_end=1 ${ZERO_MOVES} ambiguous=0 unresolved=0 refused=0 dead=1 corpus=specs commit=${commit}`);
    assert.deepEqual(specs.lines.filter((line) => line.startsWith('cite dead: ')), [
      'cite dead: specs/track-b/plan.md:1 -> src/inside.ts:999',
    ]);

    const all = await runCensus(root, ['--corpus', 'all']);
    assert.deepEqual(all.lines.filter((line) => line.startsWith('family ')), [
      `family skills: citations=1 in_range=1 past_end=0 ${ZERO_MOVES} ambiguous=0 unresolved=0 refused=0 dead=0`,
      `family specs: citations=2 in_range=1 past_end=1 ${ZERO_MOVES} ambiguous=0 unresolved=0 refused=0 dead=1`,
    ]);
    assert.match(all.totalLine, new RegExp(`^citations=3 .* corpus=all commit=${commit}$`));

    const skills = await runCensus(root);
    assert.ok(!skills.lines.some((line) => line.startsWith('track ')));
    assert.deepEqual(skills.lines.filter((line) => line.startsWith('family ')).map((line) => line.split(':')[0]), ['family skills']);
    assert.match(skills.totalLine, / corpus=skills commit=/);

    const bad = await runCensus(root, ['--corpus', 'archive']);
    assert.equal(bad.code, 2);
    assert.deepEqual(bad.errors, ['--corpus needs one of skills, specs, all']);

  } finally {
    cleanup(root);
  }
});

test('redirect table refused when malformed', async () => {
  const { root } = makeFixture();
  try {
    const tablePath = path.join(root, 'redirects.json');
    fs.writeFileSync(tablePath, '{"rules":[{"from":"old"}]}\n');
    const lines = [];
    const errors = [];
    const code = await main([], {
      repoRoot: root,
      out: (line) => lines.push(line),
      err: (line) => errors.push(line),
      redirectsPath: tablePath,
    });
    assert.equal(code, 2);
    assert.deepEqual(lines, []);
    assert.match(errors[0], /malformed/);
  } finally {
    cleanup(root);
  }
});

test('derive redirects', () => {
  const records = [];
  const add = (count, from, to) => {
    for (let index = 0; index < count; index += 1) records.push(`R100\t${from(index)}\t${to(index)}`);
  };
  add(60, (i) => `old/m${i}.ts`, (i) => `new/m${i}.ts`);
  add(2, (i) => `old/x${i}.ts`, (i) => `stray/x${i}.ts`);
  // A redundant child repeats its parent and is dropped; the hub moved elsewhere and stays.
  add(55, (i) => `old/sub/s${i}.ts`, (i) => `new/sub/s${i}.ts`);
  add(55, (i) => `old/hub/h${i}.ts`, (i) => `new/merged/hub/h${i}.ts`);
  // Too few records, then too little agreement.
  add(40, (i) => `few/f${i}.ts`, (i) => `many/f${i}.ts`);
  add(50, (i) => `mix/k${i}.ts`, (i) => `a/k${i}.ts`);
  add(10, (i) => `mix/j${i}.ts`, (i) => `b/j${i}.ts`);
  records.push('R090\told/renamed.ts\tnew/other-name.ts', 'R100\t"quoted\\tpath.ts"\t"new/quoted\\tpath.ts"');

  const derived = deriveRedirects(`${records.join('\n')}\n`);
  assert.equal(derived.records, 273);
  assert.deepEqual(derived.rules, [
    { from: 'old/', to: 'new/', records: 115, agreement: 0.9829 },
    { from: 'old/hub/', to: 'new/merged/hub/', records: 55, agreement: 1 },
  ]);
});

// A rebuild needs a repo whose history holds enough renames under one folder
// to pass a rule; 55 identical-content moves under old/ clear the 50-record bar.
test('rebuild redirects writes a table loadRedirects accepts', async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cite-drift-rebuild-'));
  const outPath = path.join(os.tmpdir(), `cite-drift-rebuild-${process.pid}.json`);
  try {
    fs.mkdirSync(path.join(root, 'old'));
    for (let index = 0; index < 55; index += 1) {
      fs.writeFileSync(path.join(root, 'old', `f${index}.ts`), `export const f${index} = ${index};\n`);
    }
    runGit(root, 'init', '-q');
    runGit(root, 'add', '-A');
    runGit(root, 'commit', '-q', '-m', 'before rename');
    runGit(root, 'mv', 'old', 'new');
    runGit(root, 'commit', '-q', '-m', 'rename old to new');

    const lines = [];
    const errors = [];
    const code = await main(['--rebuild-redirects', outPath], {
      repoRoot: root,
      out: (line) => lines.push(line),
      err: (line) => errors.push(line),
    });
    assert.equal(code, 0);
    assert.deepEqual(errors, []);
    const commit = headCommit(root);
    assert.deepEqual(lines, [
      `redirects: path=${outPath} commit=${commit.slice(0, 12)} records=55 rules=1`,
    ]);

    const parsed = JSON.parse(fs.readFileSync(outPath, 'utf8'));
    assert.deepEqual(Object.keys(parsed), ['source', 'rules']);
    assert.deepEqual(Object.keys(parsed.source), [
      'command', 'commit', 'renameRecords', 'minRecords', 'minAgreement', 'derivedBy',
    ]);
    assert.equal(parsed.source.command, 'git log -M --diff-filter=R --name-status --format= HEAD');
    assert.equal(parsed.source.commit, commit);
    assert.equal(parsed.source.renameRecords, 55);
    assert.deepEqual(loadRedirects(outPath), [
      { from: 'old/', to: 'new/', records: 55, agreement: 1 },
    ]);
    // The flagged run writes only the out-path, never inside the repo.
    assert.equal(runGit(root, 'status', '--porcelain').toString(), '');
  } finally {
    cleanup(root);
    fs.rmSync(outPath, { force: true });
  }
});

test('rebuild redirects outside a repo returns 2', async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cite-drift-rebuild-none-'));
  const outPath = path.join(os.tmpdir(), `cite-drift-rebuild-none-${process.pid}.json`);
  try {
    const lines = [];
    const errors = [];
    const code = await main(['--rebuild-redirects', outPath], {
      repoRoot: root,
      out: (line) => lines.push(line),
      err: (line) => errors.push(line),
    });
    assert.equal(code, 2);
    assert.deepEqual(lines, []);
    assert.equal(errors.length, 1);
    assert.match(errors[0], /git log failed/);
    assert.ok(!fs.existsSync(outPath));
  } finally {
    cleanup(root);
    fs.rmSync(outPath, { force: true });
  }
});

test('dead missing target', async () => {
  const { root } = makeFixture({ deadMissing: true });
  try {
    fs.rmSync(path.join(root, `${ALPHA_SKILL_ROOT}/gone/target.ts`));
    const tracked = listTrackedFiles(root);
    assert.ok(tracked.has(`${ALPHA_SKILL_ROOT}/gone/target.ts`));
    const resolved = resolveCitation(alphaCitation(root), { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'missing');
    const run = await runMain(root);
    assert.equal(run.code, 0);
    assert.deepEqual(run.lines.filter((line) => line.startsWith('cite dead: ')), [
      `cite dead: ${ALPHA_DOC}:2 -> gone/target.ts:1`,
    ]);
  } finally {
    cleanup(root);
  }
});

test('dead past end', async () => {
  const { root } = makeFixture({ deadPastEnd: true });
  try {
    const tracked = listTrackedFiles(root);
    const resolved = resolveCitation(alphaCitation(root), { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'past_end');
    assert.equal(resolved.endLine, 999);
    const run = await runMain(root);
    assert.equal(run.code, 0);
    assert.deepEqual(run.lines.filter((line) => line.startsWith('cite dead: ')), [
      `cite dead: ${ALPHA_DOC}:2 -> src/inside.ts:999`,
    ]);
  } finally {
    cleanup(root);
  }
});

test('refused .env', () => {
  const { root } = makeFixture({ dotEnv: true });
  try {
    const envFile = path.join(root, `${ALPHA_SKILL_ROOT}/config/.env.md`);
    fs.mkdirSync(path.dirname(envFile), { recursive: true });
    fs.writeFileSync(envFile, 'example=1\n');
    const tracked = listTrackedFiles(root);
    assert.ok(!tracked.has(`${ALPHA_SKILL_ROOT}/config/.env.md`));
    const resolved = resolveCitation(alphaCitation(root), { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'refused');
    assert.equal(resolved.path, null);
  } finally {
    cleanup(root);
  }
});

test('refused untracked', async () => {
  const { root } = makeFixture({ refusedUntracked: true });
  try {
    fs.writeFileSync(path.join(root, 'src/untracked.ts'), 'export const untracked = 1;\n');
    const tracked = listTrackedFiles(root);
    assert.ok(!tracked.has('src/untracked.ts'));
    const resolved = resolveCitation(alphaCitation(root), { tracked, repoRoot: root, skillRoot: ALPHA_SKILL_ROOT });
    assert.equal(resolved.status, 'refused');
    assert.equal(resolved.path, null);
    const census = buildCensus(root, tracked);
    assert.equal(census.refused, 1);
    const run = await runMain(root);
    assert.equal(run.code, 0);
    assert.match(run.lines.find((line) => line.startsWith('citations=')), /refused=1 dead=/);
  } finally {
    cleanup(root);
  }
});

test('census prefetch stores the same text git show returns', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cite-drift-batch-'));
  try {
    const docs = {
      [ALPHA_DOC]: '# Café\nThe window `src/inside.ts:3` still holds.\n',
      '.skilled/skills/beta-skill/SKILL.md': '# Beta skill\nAnother shared document.\n',
    };
    for (const [rel, text] of Object.entries({ ...docs, 'src/inside.ts': TEN_LINES })) {
      const full = path.join(root, rel);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, text);
    }
    runGit(root, 'init', '-q');
    runGit(root, 'add', '-A');
    runGit(root, 'commit', '-q', '-m', 'batch fixture');
    // The index tracks a staged path HEAD does not hold: the batch marks it
    // missing, so its cache slot is null and the census skips it.
    fs.writeFileSync(path.join(root, '.skilled/skills/beta-skill/staged.md'), 'Not committed yet.\n');
    runGit(root, 'add', '.skilled/skills/beta-skill/staged.md');

    const commit = headCommit(root);
    const readCache = new Map();
    const census = buildCensus(root, listTrackedFiles(root), readCache, { redirects: [] });

    assert.equal(census.commit, commit);
    assert.equal(census.total.citations, 1);
    assert.equal(census.total.in_range, 1);
    assert.equal(census.total.dead, 0);
    assert.deepEqual(
      census.perSkill.map((entry) => [entry.skill, entry.citations, entry.in_range]),
      [['alpha-skill', 1, 1], ['beta-skill', 0, 0]],
    );
    for (const [doc, text] of Object.entries(docs)) {
      const key = `${commit}:${doc}`;
      assert.equal(readCache.get(key), text);
      assert.equal(readCache.get(key), runGit(root, 'show', `${commit}:${doc}`).toString());
    }
    assert.equal(readCache.get(`${commit}:.skilled/skills/beta-skill/staged.md`), null);
    assert.equal(readCache.size, 3);
  } finally {
    cleanup(root);
  }
});

test('census reads a document whose name holds a line feed under its own path', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'cite-drift-newline-'));
  try {
    const docs = {
      '.skilled/skills/alpha-skill/a\nb.md': '# Split name\nThe window `src/inside.ts:3` still holds.\n',
      '.skilled/skills/alpha-skill/z.md': '# Later doc\nNo citation here.\n',
    };
    for (const [rel, text] of Object.entries({ ...docs, 'src/inside.ts': TEN_LINES })) {
      const full = path.join(root, rel);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, text);
    }
    runGit(root, 'init', '-q');
    runGit(root, 'add', '-A');
    runGit(root, 'commit', '-q', '-m', 'newline fixture');

    const commit = headCommit(root);
    const readCache = new Map();
    const census = buildCensus(root, listTrackedFiles(root), readCache, { redirects: [] });

    assert.equal(census.total.citations, 1);
    assert.equal(census.total.in_range, 1);
    for (const [doc, text] of Object.entries(docs)) {
      assert.equal(readCache.get(`${commit}:${doc}`), text);
    }
  } finally {
    cleanup(root);
  }
});
