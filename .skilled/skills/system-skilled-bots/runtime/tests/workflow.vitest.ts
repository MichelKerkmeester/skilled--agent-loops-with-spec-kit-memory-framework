// ───────────────────────────────────────────────────────────────────
// MODULE: Workflow File Tests
// ───────────────────────────────────────────────────────────────────
//
// These tests prove the workflow file shape, the cross-file step check and that a
// step whose bot's precheck fails starts no run.

import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { digestOf } from '../lib/approval.js';
import { readDefinition } from '../lib/definition.js';
import { readRunRecord } from '../lib/run-record.js';
import { runBot } from '../lib/runner.js';
import { identityStatePaths, readWorkflowApproval } from '../lib/state-root.js';
import { checkWorkflowSteps, listWorkflowFiles, parseWorkflow, readWorkflow, workflowIdOf } from '../lib/workflow.js';
import { botWorld, BOTS_CLI, commitAll, IDENTITY, runCli, stubRunCount } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

import type { BotWorld } from './runner-support.js';

const VALID = [
  'what: sort the open issues, then review them',
  'start:',
  '  kind: event',
  '  source: clickup',
  '  events: [taskStatusUpdated]',
  '  field: {path: history_items.0.after.status, equals: "code review"}',
  'steps:',
  '  - id: sort',
  '    bot: triage',
  '  - id: check',
  '    bot: review',
  '    precheck: "test -f notes/ready.md"',
  '    needs: [sort]',
].join('\n');

afterEach(() => cleanupTemp());

const FIXTURES = join(import.meta.dirname, '..', '..', 'scripts', 'fixtures');

// Copy one checker fixture's bots folder into a fresh checkout and run the verb over it. A test may
// change the copy before the run.
function workflowCheck(fixture: string | null, args: string[] = [], env: NodeJS.ProcessEnv = {}, prepare: (repo: string) => void = () => {}) {
  const repo = tempDir('bots-workflow-check-');
  if (fixture !== null) cpSync(join(FIXTURES, fixture, 'bots'), join(repo, 'bots'), { recursive: true });
  prepare(repo);
  const run = spawnSync(process.execPath, [BOTS_CLI, 'workflow', 'check', ...args, '--repo', repo], {
    encoding: 'utf8',
    env: { ...process.env, HOME: repo, ...env },
  });
  return { status: run.status, stdout: run.stdout, stderr: run.stderr };
}

describe('WF-03 workflow file shape', () => {
  it('parses a two-step file with its event start', () => {
    const parsed = parseWorkflow(VALID, 'review-chain');
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value).toEqual({
      id: 'review-chain',
      what: 'sort the open issues, then review them',
      start: {
        kind: 'event',
        source: 'clickup',
        events: ['taskStatusUpdated'],
        field: { path: 'history_items.0.after.status', equals: 'code review' },
      },
      steps: [
        { id: 'sort', bot: 'triage', precheck: null, needs: [] },
        { id: 'check', bot: 'review', precheck: 'test -f notes/ready.md', needs: ['sort'] },
      ],
    });
  });

  it('refuses a malformed file as file-invalid', () => {
    const cases = [
      parseWorkflow('steps: [', 'review-chain'),
      parseWorkflow('- a', 'review-chain'),
      parseWorkflow(VALID.replace('what: sort the open issues, then review them', 'what: ""'), 'review-chain'),
      parseWorkflow(`${VALID}\nname: extra`, 'review-chain'),
      parseWorkflow('what: x\nsteps: []', 'review-chain'),
      parseWorkflow(VALID.replace('    bot: triage', '    bot: Triage'), 'review-chain'),
      parseWorkflow(VALID, 'Review_Chain'),
      parseWorkflow(VALID.replace('  kind: event', '  kind: manual'), 'review-chain'),
      parseWorkflow('what: x\nstart: {kind: manual}\nsteps:\n  - {id: a, bot: b}', 'w'),
      parseWorkflow('what: x\nsteps:\n  - {id: a, bot: b, extra: 1}', 'w'),
      parseWorkflow('what: x\nsteps:\n  - {id: A_1, bot: b}', 'w'),
      parseWorkflow('what: x\nsteps:\n  - {id: a, bot: b, needs: [1]}', 'w'),
      parseWorkflow('what: x\nsteps:\n  - {id: a, bot: b, precheck: 5}', 'w'),
      parseWorkflow('', 'w'),
      parseWorkflow('just text', 'w'),
    ];
    for (const result of cases) {
      expect(result).toMatchObject({ ok: false, reason: 'file-invalid' });
    }
  });

  it('refuses a step id used twice', () => {
    expect(parseWorkflow(VALID.replace('  - id: check', '  - id: sort'), 'review-chain')).toMatchObject({
      ok: false,
      reason: 'duplicate-id',
    });
  });

  it('refuses a needs entry no step declares, and a needs cycle', () => {
    expect(parseWorkflow(VALID.replace('needs: [sort]', 'needs: [sorting]'), 'review-chain')).toMatchObject({
      ok: false,
      reason: 'needs-unknown',
    });
    expect(parseWorkflow(VALID.replace('needs: [sort]', 'needs: [check]'), 'review-chain')).toEqual({
      ok: false,
      reason: 'needs-cycle',
      detail: 'check -> check',
    });
    const loop = 'what: x\nsteps:\n  - id: a\n    bot: one\n    needs: [b]\n  - id: b\n    bot: two\n    needs: [a]\n';
    expect(parseWorkflow(loop, 'loop')).toEqual({ ok: false, reason: 'needs-cycle', detail: 'a -> b -> a' });
  });

  it('refuses an unknown event source by name', () => {
    expect(parseWorkflow(VALID.replace('  source: clickup', '  source: jira'), 'review-chain')).toMatchObject({
      ok: false,
      reason: 'event-source-unknown',
    });
  });

  it('reads and lists workflow files by their suffix', () => {
    const dir = tempDir('workflow-');
    writeFileSync(join(dir, 'review-chain.workflow.yaml'), VALID);
    writeFileSync(join(dir, 'notes.yaml'), 'x: 1');
    mkdirSync(join(dir, 'nested.workflow.yaml'));
    writeFileSync(join(dir, 'other.workflow.yml'), VALID);
    symlinkSync(join(dir, 'review-chain.workflow.yaml'), join(dir, 'linked.workflow.yaml'));
    expect(listWorkflowFiles(dir)).toEqual(['linked.workflow.yaml', 'other.workflow.yml', 'review-chain.workflow.yaml']);
    expect(readWorkflow(join(dir, 'linked.workflow.yaml'))).toEqual({ ok: false, reason: 'file-invalid', detail: 'symlink' });
    expect(readWorkflow(join(dir, 'other.workflow.yml'))).toMatchObject({ ok: false, reason: 'file-invalid' });
    expect(listWorkflowFiles(join(dir, 'absent'))).toEqual([]);
    const read = readWorkflow(join(dir, 'review-chain.workflow.yaml'));
    if (!read.ok) throw new Error(read.reason);
    expect(read.value.id).toBe('review-chain');
    expect(readWorkflow(join(dir, 'missing.workflow.yaml'))).toMatchObject({ ok: false, reason: 'file-invalid' });
    expect(workflowIdOf('review-chain.workflow.yaml')).toBe('review-chain');
    execFileSync('mkfifo', [join(dir, 'pipe.workflow.yaml')]);
    expect(readWorkflow(join(dir, 'pipe.workflow.yaml'))).toEqual({ ok: false, reason: 'file-invalid', detail: 'not a regular file' });
    expect(workflowIdOf('.workflow.yaml')).toBeNull();
  });

  it('checks a valid workflow file from the CLI with exit 0 and a malformed one with exit 1', () => {
    const clean = workflowCheck('workflow-clean');
    expect(clean.status).toBe(0);
    expect(clean.stdout).toContain('PASS: workflow: bots/review-chain.workflow.yaml parses as review-chain with 2 step(s)');
    expect(clean.stdout.split('\n').filter((line) => line !== '').every((line) => /^\w+: workflow(-steps|-chain|\.[a-z-]+)?: /.test(line))).toBe(true);
    const broken = workflowCheck('workflow-file-invalid');
    expect(broken.status).toBe(1);
    expect(broken.stdout).toContain('FAIL: workflow.file-invalid: ');
  });

  it('prints one JSON document, and the error object with exit 2 when there is no bots folder', () => {
    const clean = workflowCheck('workflow-clean', ['--json']);
    expect(clean.status).toBe(0);
    const doc = JSON.parse(clean.stdout) as { version: number; findings: { status: string; id: string }[] };
    expect(doc.version).toBe(1);
    expect(doc.findings.map((finding) => `${finding.status} ${finding.id}`)).toEqual(['PASS workflow', 'PASS workflow-steps', 'PASS workflow-chain']);
    const missing = workflowCheck(null, ['--json']);
    expect(missing.status).toBe(2);
    expect(missing.stdout).toBe('');
    expect(JSON.parse(missing.stderr)).toMatchObject({ version: 1, reason: 'definitions-missing', class: null });
  });

  it('stays open inside a bot run', () => {
    const inRun = workflowCheck('workflow-clean', [], { SKILLED_BOT_RUN_ID: 'x' });
    expect(inRun.status).toBe(0);
    expect(inRun.stderr).not.toContain('child-write-refused');
    expect(inRun.stdout).toContain('PASS: workflow-steps: ');
  });

  it('fails a file whose message carries a line separator instead of dropping it', () => {
    const broken = workflowCheck('workflow-clean', [], {}, (repo) => {
      const path = join(repo, 'bots', 'review-chain.workflow.yaml');
      writeFileSync(path, `${readFileSync(path, 'utf8')}"bad\u2028key": 1\n`);
    });
    expect(broken.status).toBe(1);
    expect(broken.stdout).toContain('FAIL: workflow.file-invalid: ');
  });

  it('refuses a workflow subverb other than check', () => {
    const run = spawnSync(process.execPath, [BOTS_CLI, 'workflow', 'lint'], { encoding: 'utf8' });
    expect(run.status).toBe(2);
    expect(run.stderr.startsWith('bots: workflow needs check')).toBe(true);
  });

  it('prints a quarantined event as WARN and still exits 0', () => {
    const stateRoot = tempDir('bots-workflow-state-');
    const quarantine = identityStatePaths(stateRoot, 'local/tool').requests.quarantine;
    mkdirSync(quarantine, { recursive: true });
    writeFileSync(join(quarantine, 'rq-1.json'), '{"source":"clickup"}');
    const run = workflowCheck('workflow-clean', [], { SKILLED_BOTS_STATE_ROOT: stateRoot });
    expect(run.status).toBe(0);
    expect(run.stdout).toContain('WARN: workflow.quarantined-events: ');
  });
});

describe('WF-05 step precheck', () => {
  it('passes steps whose bots declare the precheck each step names', () => {
    const parsed = parseWorkflow(VALID, 'review-chain');
    if (!parsed.ok) throw new Error(parsed.reason);
    const bots = new Map([
      ['triage', { precheck: null }],
      ['review', { precheck: 'test -f notes/ready.md' }],
    ]);
    expect(checkWorkflowSteps(parsed.value, bots)).toEqual([]);
  });

  it('fails a step whose bot does not declare the precheck it names', () => {
    const parsed = parseWorkflow(VALID, 'review-chain');
    if (!parsed.ok) throw new Error(parsed.reason);
    const withoutPrecheck = new Map([
      ['triage', { precheck: null }],
      ['review', { precheck: null }],
    ]);
    expect(checkWorkflowSteps(parsed.value, withoutPrecheck)).toEqual([
      {
        reason: 'step-precheck-mismatch',
        step: 'check',
        detail: 'step check names precheck "test -f notes/ready.md" but bots/review/BOT.md declares none',
      },
    ]);
    const withPrecheck = new Map([
      ['triage', { precheck: null }],
      ['review', { precheck: 'test -f notes/ready.md' }],
    ]);
    expect(checkWorkflowSteps(parsed.value, withPrecheck)).toEqual([]);
    const omitted = parseWorkflow(VALID.replace('    precheck: "test -f notes/ready.md"\n', ''), 'review-chain');
    if (!omitted.ok) throw new Error(omitted.reason);
    expect(checkWorkflowSteps(omitted.value, withPrecheck)).toEqual([
      {
        reason: 'step-precheck-mismatch',
        step: 'check',
        detail: 'step check names precheck none but bots/review/BOT.md declares "test -f notes/ready.md"',
      },
    ]);
  });

  it('fails a step naming a bot with no parsed BOT.md', () => {
    const parsed = parseWorkflow(VALID, 'review-chain');
    if (!parsed.ok) throw new Error(parsed.reason);
    const bots = new Map([['triage', { precheck: null }]]);
    expect(checkWorkflowSteps(parsed.value, bots)).toEqual([
      {
        reason: 'step-bot-unknown',
        step: 'check',
        detail: 'step check names bot review, which has no parsed bots/review/BOT.md',
      },
    ]);
  });

  it('fails a precheck mismatch from the CLI and passes once the bot declares it', () => {
    const mismatch = workflowCheck('workflow-step-precheck-mismatch');
    expect(mismatch.status).toBe(1);
    expect(mismatch.stdout).toContain('FAIL: workflow.step-precheck-mismatch: ');
    expect(workflowCheck('workflow-clean').status).toBe(0);
  });
});

describe('WF-05 precheck gate', () => {
  it(
    'records precheck-failed for the second step and starts no run',
    async () => {
      const world = botWorld();
      writeFileSync(
        join(world.checkoutRoot, 'bots', 'tidy-then-gated.workflow.yaml'),
        [
          'what: tidy the notes, then the gated step',
          'steps:',
          '  - id: tidy',
          '    bot: manual-ok',
          '  - id: gated',
          '    bot: failing-precheck',
          '    precheck: "exit 3"',
          '    needs: [tidy]',
        ].join('\n'),
      );
      const workflow = readWorkflow(join(world.checkoutRoot, 'bots', 'tidy-then-gated.workflow.yaml'));
      if (!workflow.ok) throw new Error(workflow.reason);
      const bots = new Map(
        ['manual-ok', 'failing-precheck'].map((id) => {
          const definition = readDefinition(join(world.checkoutRoot, 'bots', id, 'BOT.md'));
          if (!definition.ok) throw new Error(definition.reason);
          return [id, { precheck: definition.value.precheck }] as const;
        }),
      );
      expect(checkWorkflowSteps(workflow.value, bots)).toEqual([]);

      const outcome = await runBot(world.input('failing-precheck'));
      expect(outcome).toMatchObject({ kind: 'refused', cause: 'precheck-failed' });
      if (outcome.runId === null) throw new Error('no run id');
      const read = readRunRecord(world.stateRoot, IDENTITY, outcome.runId);
      if (!read.ok) throw new Error(read.reason);
      expect(read.value.record.exit).toMatchObject({ reason: 'precheck-failed' });

      expect(stubRunCount(world)).toBe(0);
      const inbox = identityStatePaths(world.stateRoot, IDENTITY).requests.inbox;
      expect(existsSync(inbox) ? readdirSync(inbox) : []).toEqual([]);
    },
    60_000,
  );
});

/** Two steps, the second needing the first. */
const PAIR = [
  'what: tidy the notes twice',
  'steps:',
  '  - id: one',
  '    bot: manual-ok',
  '  - id: two',
  '    bot: manual-ok',
  '    needs: [one]',
].join('\n');

/**
 * Write one workflow file beside a world's bot folders and commit it, the way
 * a declared chain reaches an operator's checkout.
 *
 * @returns The path of the file.
 */
function writeWorkflow(world: BotWorld, id: string, text: string): string {
  const path = join(world.checkoutRoot, 'bots', `${id}.workflow.yaml`);
  writeFileSync(path, text);
  commitAll(world.checkoutRoot);
  return path;
}

describe('WF-10 approve', () => {
  it('approves a workflow file by its sha256 and prints the digest', () => {
    const world = botWorld();
    const path = writeWorkflow(world, 'pair', PAIR);
    const digest = digestOf(readFileSync(path));

    const run = runCli(world, ['workflow', 'approve', 'pair']);
    expect(run.status).toBe(0);
    expect(run.stdout).toBe(`bots: approved workflow pair ${digest}\n`);
    expect(readWorkflowApproval(world.stateRoot, IDENTITY, 'pair')).toBe(digest);

    const json = runCli(world, ['workflow', 'approve', 'pair', '--json']);
    expect(json.status).toBe(0);
    expect(json.stdout.trimEnd().split('\n')).toHaveLength(1);
    expect(JSON.parse(json.stdout)).toEqual({ version: 1, workflowId: 'pair', digest });
  });

  it('refuses every form inside a bot run before the parser', () => {
    const world = botWorld({ SKILLED_BOT_RUN_ID: 'x' });
    writeWorkflow(world, 'pair', PAIR);
    const forms = [
      ['workflow', 'approve', 'pair'],
      ['workflow', 'approve'],
      ['workflow', '--json', 'approve', 'pair'],
      ['--', 'workflow', 'approve', 'pair'],
      ['workflow', '--', 'approve', 'pair'],
      ['workflow', 'approve', '--', 'pair'],
      ['--repo', 'workflow', 'workflow', 'approve', 'pair'],
      ['workflow', 'approve', 'pair', '--json'],
    ];
    for (const form of forms) {
      const refused = runCli(world, form);
      const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';
      expect(refused.status, form.join(' ')).toBe(2);
      expect(firstLine, form.join(' ')).toBe('bots: child-write-refused: workflow runs no write inside a bot run');
    }
    expect(readWorkflowApproval(world.stateRoot, IDENTITY, 'pair')).toBeNull();
  });

  it('refuses a missing workflow file with exit 4 and writes nothing', () => {
    const world = botWorld();
    writeWorkflow(world, 'pair', PAIR);

    const missing = runCli(world, ['workflow', 'approve', 'nope']);
    expect(missing.status).toBe(4);
    expect(missing.stderr).toContain('workflow.file-invalid');
    expect(readWorkflowApproval(world.stateRoot, IDENTITY, 'nope')).toBeNull();

    const missingJson = runCli(world, ['workflow', 'approve', 'nope', '--json']);
    expect(missingJson.status).toBe(4);
    expect(missingJson.stdout).toBe('');
    expect(JSON.parse(missingJson.stderr.trim())).toMatchObject({ reason: 'workflow.file-invalid', version: 1 });

    const noId = runCli(world, ['workflow', 'approve']);
    const firstLine = (noId.stderr + noId.stdout).trim().split(/\r?\n/)[0] ?? '';
    expect(noId.status).toBe(2);
    expect(firstLine).toBe('bots: workflow approve needs a workflow id');

    const extra = runCli(world, ['workflow', 'approve', 'pair', 'extra']);
    const extraLine = (extra.stderr + extra.stdout).trim().split(/\r?\n/)[0] ?? '';
    expect(extra.status).toBe(2);
    expect(extraLine).toBe('bots: unexpected argument: extra');

    const bogus = runCli(world, ['workflow', 'bogus']);
    const bogusLine = (bogus.stderr + bogus.stdout).trim().split(/\r?\n/)[0] ?? '';
    expect(bogus.status).toBe(2);
    expect(bogusLine).toBe('bots: workflow needs check or approve');
  });

  it('refuses bots enqueue --source chain with exit 2', () => {
    const world = botWorld();
    const refused = runCli(world, ['enqueue', 'manual-ok', '--source', 'chain', '--key', 'k']);
    const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';
    expect(refused.status).toBe(2);
    expect(firstLine.startsWith('bots: enqueue --source chain is written only by the drain')).toBe(true);
  });

  it('refuses bots enqueue --source answer and --source git-commit with exit 2', () => {
    const world = botWorld();
    const sources = [
      ['answer', 'bots: enqueue --source answer is written only by bots answer'],
      ['git-commit', 'bots: enqueue --source git-commit is written only by bots enqueue --git-commit'],
    ];
    for (const [source, text] of sources) {
      const refused = runCli(world, ['enqueue', 'manual-ok', '--source', source, '--key', 'k']);
      const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';
      expect(refused.status, source).toBe(2);
      expect(firstLine.startsWith(text), source).toBe(true);
    }
  });

  it('refuses bots enqueue with a second positional as an unexpected argument', () => {
    const world = botWorld();
    const refused = runCli(world, ['enqueue', 'manual-ok', 'extra', '--source', 'webhook', '--key', 'k']);
    const firstLine = (refused.stderr + refused.stdout).trim().split(/\r?\n/)[0] ?? '';
    expect(refused.status).toBe(2);
    expect(firstLine).toBe('bots: unexpected argument: extra');
  });
});
