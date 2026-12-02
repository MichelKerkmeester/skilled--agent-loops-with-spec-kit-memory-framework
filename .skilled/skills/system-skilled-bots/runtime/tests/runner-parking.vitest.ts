// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Runner Parking Tests
// ───────────────────────────────────────────────────────────────────
//
// What a parked run proves: the item it writes, the hold it puts on its bot
// and the resume an answer starts, and the working place its prompt names.

import { execFileSync } from 'node:child_process';
import { chmodSync, existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { answerItem } from '../lib/answer.js';
import { WORKING_PLACE_PREFIX, workingPlaceLine } from '../lib/dispatch.js';
import { listNeedsYouItems, needsYouExpiry, readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { EXIT_CODES, exitCodeFor, runBot } from '../lib/runner.js';
import { readRunRecord } from '../lib/run-record.js';
import { identityStatePaths, recordFile, writeStandingGrant } from '../lib/state-root.js';
import { cleanupTemp, isolatedEnv, tempDir } from './support.js';
import { approveBots, botWorld, filesUnder, IDENTITY, runCli, STUB_DIR, stubReceipt, stubRunCount, writeBot } from './runner-support.js';
import { answeredAs, item, leases, record, speak } from './runner-case-support.js';

import type { RunRecord } from '../lib/run-record.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

describe('needs-you decisions', () => {
  it('parks a run whose child asks, writes one item, releases the lease and lists it in the inbox', async () => {
    const world = botWorld();
    const run = runCli(world, ['run', 'needs-decision']);
    expect(run.status).toBe(EXIT_CODES.awaitingDecision);
    const items = readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou);
    expect(items).toHaveLength(1);
    const itemId = (items[0] as string).replace(/\.json$/, '');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value).toMatchObject({
      runId: itemId,
      botId: 'needs-decision',
      question: 'Merge the fix branch or open a PR?',
      options: ['merge', 'open a PR'],
      specFolder: 'specs/demo/002-merge',
      answer: null,
    });
    expect(parked.value.prompt).toContain('Bound spec folder: specs/demo/002-merge.');
    const rec = readRunRecord(world.stateRoot, IDENTITY, itemId);
    if (!rec.ok) throw new Error(rec.reason);
    expect(rec.value.record.exit).toMatchObject({ reason: 'awaiting-decision', class: 'operator', needsYouItemId: itemId });
    expect(leases(world)).toEqual([]);

    const inbox = runCli(world, ['inbox']);
    expect(inbox.status).toBe(0);
    expect(inbox.stdout).toContain(`open\t${itemId}\tneeds-decision`);
    expect(inbox.stdout).toContain('Merge the fix branch or open a PR?');
  });

  it('parks a Claude Code run whose stream-json result event carries the marker', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('claude-decision'));
    expect(stubRunCount(world)).toBe(1);
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value).toMatchObject({ question: 'Delete the stale notes?', options: ['delete', 'keep'] });
    expect(record(world, outcome).exit).toMatchObject({ reason: 'awaiting-decision', class: 'operator' });
  });

  it('parks a read-only OpenCode run whose json text event carries the marker, with the read-only allowlist in its child', async () => {
    const world = botWorld();
    writeBot(world, 'oc-decision', '---\nid: oc-decision\ntrigger: {kind: manual}\nruntime: {kind: cli-opencode}\nisolation: shared\nsandbox: read-only\n---\nReview the notes and ask before deleting any.\nSTUB:decide=Delete the stale notes?\nSTUB:option=delete\nSTUB:option=keep\n');
    const outcome = await runBot(world.input('oc-decision'));
    expect(stubRunCount(world)).toBe(1);
    const seen = stubReceipt(world, outcome.runId as string) as { argv?: string[]; env: Record<string, string> } | null;
    // The allowlist rides in the child's inline config, at the top level and on the agent the
    // run names; argv alone would not show it.
    const readOnly = { '*': 'deny', read: 'allow', grep: 'allow', glob: 'allow', list: 'allow', external_directory: 'deny' };
    const inline = JSON.parse(seen?.env.OPENCODE_CONFIG_CONTENT ?? 'null') as { permission: Record<string, string>; agent: { build: { permission: Record<string, string> } } };
    expect(inline.permission).toEqual(readOnly);
    expect(Object.keys(inline.permission)[0]).toBe('*');
    expect(inline.agent.build.permission).toEqual(readOnly);
    const argv = seen?.argv ?? [];
    expect(argv[argv.indexOf('--agent') + 1]).toBe('build');
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value).toMatchObject({ question: 'Delete the stale notes?', options: ['delete', 'keep'] });
    expect(record(world, outcome).posture).toMatchObject({ sandbox: 'read-only', executorKind: 'cli-opencode' });
  });

  it('refuses a read-only OpenCode run before dispatch when its resolved agent leaves a write action open', async () => {
    const world = botWorld();
    writeBot(world, 'oc-open', '---\nid: oc-open\ntrigger: {kind: manual}\nruntime: {kind: cli-opencode}\nisolation: shared\nsandbox: read-only\n---\nReview the notes.\n');
    // What OpenCode would resolve when a config source it orders after the inline rules re-allows the shell.
    writeFileSync(join(world.checkoutRoot, '.stub-opencode-agents.json'), JSON.stringify([
      { id: 'build', permissions: [{ action: '*', resource: '*', effect: 'deny' }, { action: 'read', resource: '*', effect: 'allow' }, { action: 'shell', resource: '*', effect: 'allow' }] },
    ]));
    const outcome = await runBot(world.input('oc-open'));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'read-only-unconfined' });
    expect(exitCodeFor(outcome)).toBe(EXIT_CODES.refused);
    expect(stubRunCount(world)).toBe(0);
    expect(record(world, outcome).exit).toMatchObject({ reason: 'read-only-unconfined', class: 'environment' });
    expect(record(world, outcome).exit.refusal?.detail).toContain('shell:*=allow');
  });

  it('parks a read-only Mistral Vibe run from a private lineage folder, with only the read tools enabled', async () => {
    const world = botWorld();
    writeBot(world, 'vibe-decision', '---\nid: vibe-decision\ntrigger: {kind: manual}\nruntime: {kind: cli-mistral-vibe, model: deepseek-flash}\nisolation: shared\nsandbox: read-only\n---\nReview the notes and ask before deleting any. VIBE-PROMPT-TEXT-5d1e\nSTUB:decide=Delete the stale notes?\nSTUB:option=delete\n');
    const outcome = await runBot(world.input('vibe-decision'));
    expect(stubRunCount(world)).toBe(1);
    const seen = stubReceipt(world, outcome.runId as string) as { argv?: string[]; cwd?: string; env: Record<string, string> } | null;
    const argv = seen?.argv ?? [];
    expect(argv.flatMap((arg, index) => (arg === '--enabled-tools' ? [argv[index + 1]] : []))).toEqual(['read_file', 'grep']);
    // The builder's lineage-local home reaches the child, and the lineage folder is gone after the run.
    expect(seen?.env.VIBE_HOME).toBe(join(seen?.cwd as string, 'vibe-home'));
    // The session-start hook would otherwise rebuild stale dist output outside any tool.
    expect(seen?.env.SPECKIT_DIST_AUTO_REBUILD).toBe('0');
    expect(existsSync(seen?.cwd as string)).toBe(false);
    // The child starts in its lineage folder, so the prompt names the checkout it reads through.
    expect((seen as { prompt?: string } | null)?.prompt).toContain(`The repository checkout is ${world.checkoutRoot}.`);
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value).toMatchObject({ question: 'Delete the stale notes?', options: ['delete'] });
    const rec = record(world, outcome);
    expect(rec.posture).toMatchObject({ sandbox: 'read-only', executorKind: 'cli-mistral-vibe', model: 'deepseek-flash' });
    // The export record is kept beside the receipts, and the run folder holds no prompt.
    const exported = JSON.parse(readFileSync(join(rec.evidence.receiptDir as string, 'vibe-export.json'), 'utf8')) as { config: { enabled_tools: string[] } };
    expect(exported.config.enabled_tools).toEqual(['read_file', 'grep']);
    for (const file of filesUnder(rec.evidence.runFolder)) {
      expect(readFileSync(file, 'utf8'), file).not.toContain('VIBE-PROMPT-TEXT-5d1e');
    }
  });

  it('fails a Mistral Vibe run that exits 0 while its export record says it did not finish', async () => {
    const world = botWorld();
    writeBot(world, 'vibe-unfinished', '---\nid: vibe-unfinished\ntrigger: {kind: manual}\nruntime: {kind: cli-mistral-vibe, model: deepseek-flash}\nisolation: shared\nsandbox: read-only\n---\nReview the notes.\nSTUB:export-exit=1\n');
    const outcome = await runBot(world.input('vibe-unfinished'));
    expect(stubRunCount(world)).toBe(1);
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'vibe-run-unfinished', class: 'environment' });
    expect(exitCodeFor(outcome)).toBe(EXIT_CODES.runFailure);
    const rec = record(world, outcome);
    expect(rec.exit).toMatchObject({ reason: 'vibe-run-unfinished', class: 'environment' });
    const exported = JSON.parse(readFileSync(join(rec.evidence.receiptDir as string, 'vibe-export.json'), 'utf8')) as { exit_code: number };
    expect(exported.exit_code).toBe(1);
  });

  it('still refuses OpenCode and Mistral Vibe for a write-capable posture, before dispatch', async () => {
    const world = botWorld();
    writeBot(world, 'oc-write', '---\nid: oc-write\ntrigger: {kind: manual}\nruntime: {kind: cli-opencode}\nisolation: shared\nsandbox: workspace-write\n---\nTidy the notes.\n');
    writeBot(world, 'vibe-write', '---\nid: vibe-write\ntrigger: {kind: manual}\nruntime: {kind: cli-mistral-vibe, model: deepseek-flash}\nisolation: shared\nsandbox: danger-full-access\n---\nTidy the notes.\n');
    for (const bot of ['oc-write', 'vibe-write']) {
      const outcome = await runBot(world.input(bot));
      expect(outcome).toMatchObject({ kind: 'refused', cause: 'posture-refused' });
      expect(record(world, outcome).exit.refusal?.detail).toContain('posture-unhonorable');
    }
    expect(stubRunCount(world)).toBe(0);
  });

  it('classes an empty question as an author failure and writes no item', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('decide-empty'));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'decision-marker-empty', class: 'author' });
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou)).toEqual([]);
  });

  it('keeps the timeout class when a marker was printed before the timeout', async () => {
    const world = botWorld();
    writeBot(world, 'ask-then-hang', '---\nid: ask-then-hang\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\nbudget: {timeoutSeconds: 1}\n---\nAsk, then hang.\nSTUB:decide=Which one?\nSTUB:sleep=30\n');
    const outcome = await runBot(world.input('ask-then-hang'));
    expect(outcome).toMatchObject({ kind: 'failed', reason: 'timeout' });
    expect(readdirSync(identityStatePaths(world.stateRoot, IDENTITY).needsYou)).toEqual([]);
  }, 30_000);

  it('lists an 8-day-old item as expired without rewriting it', async () => {
    const world = botWorld();
    const created = new Date(Date.now() - 8 * 24 * 60 * 60 * 1000);
    const written = writeNeedsYouItem(world.stateRoot, item(world, { createdAt: created.toISOString(), expiresAt: needsYouExpiry(created, 7) }));
    if (!written.ok) throw new Error(written.reason);
    const before = readFileSync(written.value, 'utf8');
    const inbox = runCli(world, ['inbox']);
    expect(inbox.stdout).toContain('expired\tparked-1\tmanual-ok');
    expect(readFileSync(written.value, 'utf8')).toBe(before);
    expect(JSON.parse(before).answer).toBeNull();
  });

  it('holds a bot while it has an open item, and releases the hold once answered or expired', async () => {
    const world = botWorld();
    writeNeedsYouItem(world.stateRoot, item(world));
    const held = await runBot(world.input('manual-ok'));
    expect(held).toMatchObject({ kind: 'refused', cause: 'awaiting-decision-hold', itemId: 'parked-1' });
    expect(record(world, held).exit).toMatchObject({ reason: 'blockedStop', refusal: { cause: 'awaiting-decision-hold', itemId: 'parked-1' } });
    expect(stubRunCount(world)).toBe(0);
    expect(leases(world)).toEqual([]);
    const cli = runCli(world, ['run', 'manual-ok']);
    expect(cli.status).toBe(EXIT_CODES.refused);
    expect(cli.stderr).toContain('bots inbox');

    writeNeedsYouItem(world.stateRoot, item(world, { answer: { text: 'keep', answeredAt: new Date().toISOString() } }));
    expect((await runBot(world.input('manual-ok'))).kind).toBe('completed');

    const created = new Date(Date.now() - 8 * 24 * 60 * 60 * 1000);
    writeNeedsYouItem(world.stateRoot, item(world, { createdAt: created.toISOString(), expiresAt: needsYouExpiry(created, 7) }));
    expect((await runBot(world.input('manual-ok'))).kind).toBe('completed');
  });

  it('starts a resumed run from a resume request with the question, the answer and the same spec folder', async () => {
    const world = botWorld();
    approveBots(world);
    writeNeedsYouItem(world.stateRoot, item(world, { answer: { text: 'keep them', answeredAt: new Date().toISOString() } }));
    const outcome = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'req-9', itemId: 'parked-1' } }));
    expect(outcome.kind).toBe('completed');
    if (outcome.runId === null) throw new Error('no run');
    expect(outcome.runId).not.toBe('parked-1');
    const rec = record(world, outcome);
    expect(rec.request).toMatchObject({ requestId: 'req-9', resumedItemId: 'parked-1' });
    expect(rec.dispatch.source).toBe('resume');
    const seen = stubReceipt(world, outcome.runId);
    expect(seen?.prompt).toContain('Question: Keep the old notes?');
    expect(seen?.prompt).toContain('Answer: keep them');
    expect(seen?.prompt).toContain('Bound spec folder: specs/demo/001-tidy.');
  });

  it('refuses a resumed run whose answer holds a secret, naming the key', async () => {
    const world = botWorld({ PLANTED_TOKEN: 'answer-secret-31xz' });
    approveBots(world);
    writeNeedsYouItem(world.stateRoot, item(world, { answer: { text: 'use answer-secret-31xz', answeredAt: new Date().toISOString() } }));
    const outcome = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'req-1', itemId: 'parked-1' } }));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'body-secret' });
    if (outcome.kind !== 'refused') throw new Error('expected a refusal');
    expect(outcome.detail).toContain('answer holds a literal of key PLANTED_TOKEN');
    expect(stubRunCount(world)).toBe(0);
  });

  it('writes the grant from the parked question', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak('[NEEDS-DECISION] delete the stale branch?\n') }));
    expect(outcome.kind).toBe('awaiting-decision');
    if (outcome.kind !== 'awaiting-decision') throw new Error('expected a parked run');
    const parked = readNeedsYouItem(world.stateRoot, IDENTITY, outcome.itemId);
    if (!parked.ok) throw new Error(parked.reason);
    expect(parked.value.grants).toEqual({
      kind: 'delete',
      action: 'delete the stale branch?',
      rung: 'kind',
      scope: null,
      grantedBy: null,
      grantedAt: null,
    });

    // A declaration outside the seven kinds is the bot's own mistake, so the run fails and parks nothing.
    const invalidWorld = botWorld();
    const invalid = await runBot(invalidWorld.input('manual-ok', { buildCommand: speak('[NEEDS-DECISION] [ACTION: transfer] Move the balance?\n') }));
    expect(invalid).toMatchObject({ kind: 'failed', reason: 'action-kind-invalid', class: 'author' });
    expect(readdirSync(identityStatePaths(invalidWorld.stateRoot, IDENTITY).needsYou)).toEqual([]);
  }, 30_000);

  it('fills the grant on the memory-proposal branch', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok', { buildCommand: speak('done\n[REMEMBER] user Prefers ISO dates.\n') }));
    expect(outcome.kind).toBe('completed');
    const items = listNeedsYouItems(world.stateRoot, IDENTITY).items;
    expect(items).toHaveLength(1);
    const proposal = items[0]?.item;
    if (proposal === undefined) throw new Error('no proposal');
    expect(proposal.question).toBe('Remember this fact for manual-ok: Prefers ISO dates.');
    expect(proposal.grants).toEqual({
      kind: 'other',
      action: proposal.question.slice(0, 120),
      rung: 'bot',
      scope: null,
      grantedBy: null,
      grantedAt: null,
    });
  }, 30_000);

  it('carries one grant line on the resumed record', async () => {
    const world = botWorld();
    const parked = await runBot(world.input('manual-ok', { buildCommand: speak('[NEEDS-DECISION] delete the stale branch?\n') }));
    if (parked.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${parked.kind}`);
    const itemId = parked.itemId;
    const answered = answerItem({ checkoutRoot: world.checkoutRoot, itemId, text: 'no', env: world.env, surface: 'terminal', actor: 'ada' });
    expect(answered.ok).toBe(true);

    const resumed = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'rq-resume', itemId }, buildCommand: speak('done\n') }));
    expect(resumed.kind).toBe('completed');
    expect(record(world, resumed).request.grant).toEqual({ itemId, kind: 'delete', scope: 'deny', by: 'ada' });
    // A run that resumed no granted item carries no grant key at all.
    expect(record(world, parked).request).not.toHaveProperty('grant');
  }, 30_000);

  it('IO-31 names the standing grant that answered on the item and on the resumed record', async () => {
    const world = botWorld();
    const granted = writeStandingGrant(world.stateRoot, IDENTITY, { botId: 'manual-ok', kind: 'send', grantedBy: 'ada', hours: 1 });
    if (!granted.ok) throw new Error(granted.reason);
    const parked = await runBot(world.input('manual-ok', { buildCommand: speak('[NEEDS-DECISION] Email the weekly notes to the team?\n') }));
    if (parked.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${parked.kind}`);
    const itemId = parked.itemId;
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, itemId);
    if (!item.ok) throw new Error(item.reason);
    expect(item.value.answer).toMatchObject({ text: 'approve', by: 'ada', scope: 'once', grantId: 'manual-ok.send' });

    const resumed = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'rq-resume', itemId }, buildCommand: speak('done\n') }));
    expect(resumed.kind).toBe('completed');
    expect(record(world, resumed).request.grant).toEqual({ itemId, kind: 'send', scope: 'once', by: 'ada', grantId: 'manual-ok.send' });
  }, 30_000);
});

describe('working place', () => {
  const PARK_EDIT_BOT = '---\nid: park-edit\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: worktree\n---\nEdit the notes and ask before keeping them.\nSTUB:park-edit=parked.md\n';

  /** The record's evidence, read from the record file rather than from a copy in the run folder. */
  function evidenceOf(world: BotWorld, runId: string) {
    return (JSON.parse(readFileSync(recordFile(world.stateRoot, IDENTITY, runId), 'utf8')) as RunRecord).evidence;
  }

  /** The branch the checkout is on, read the way the runner reads it. */
  function checkoutBranchOf(checkoutRoot: string): string {
    return execFileSync('git', ['-C', checkoutRoot, 'rev-parse', '--abbrev-ref', 'HEAD'], { encoding: 'utf8', env: isolatedEnv() }).trim();
  }

  function placeLines(prompt: string): string[] {
    return prompt.split('\n').filter((entry) => entry.startsWith(WORKING_PLACE_PREFIX));
  }

  it('shared run branch', async () => {
    const world = botWorld();
    const outcome = await runBot(world.input('manual-ok'));
    expect(outcome.kind).toBe('completed');
    const runId = outcome.runId as string;
    const evidence = evidenceOf(world, runId);
    const branch = checkoutBranchOf(world.checkoutRoot);
    expect(evidence.branch).toBe(branch);
    expect(evidence.worktreePath).toBeNull();
    const line = workingPlaceLine({ path: world.checkoutRoot, branch, runFolder: evidence.runFolder });
    expect(placeLines(stubReceipt(world, runId)?.prompt ?? '')).toEqual([line]);
  });

  it('detached head', async () => {
    const world = botWorld();
    execFileSync('git', ['-C', world.checkoutRoot, 'checkout', '-q', '--detach'], { env: isolatedEnv(), stdio: 'ignore' });
    const outcome = await runBot(world.input('manual-ok'));
    expect(outcome.kind).toBe('completed');
    const runId = outcome.runId as string;
    const evidence = evidenceOf(world, runId);
    expect(evidence.branch).toBeNull();
    const line = workingPlaceLine({ path: world.checkoutRoot, branch: null, runFolder: evidence.runFolder });
    const lines = placeLines(stubReceipt(world, runId)?.prompt ?? '');
    expect(lines).toEqual([line]);
    expect(lines[0]).not.toContain(' on branch ');
  });

  it('unreadable branch', async () => {
    const realGit = execFileSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).trim();
    const folder = tempDir('bots-git-');
    const fake = join(folder, 'git');
    writeFileSync(fake, ['#!/bin/sh', 'for a in "$@"; do [ "$a" = "--abbrev-ref" ] && exit 1; done', `exec ${realGit} "$@"`, ''].join('\n'));
    chmodSync(fake, 0o755);
    const world = botWorld({ PATH: [folder, STUB_DIR, dirname(process.execPath), '/usr/bin', '/bin'].join(':') });
    const outcome = await runBot(world.input('manual-ok'));
    // A git that cannot answer the branch question never refuses the run.
    expect(outcome.kind).toBe('completed');
    expect(stubRunCount(world)).toBe(1);
    expect(evidenceOf(world, outcome.runId as string).branch).toBeNull();
  });

  it('refusal records neither', async () => {
    const world = botWorld({ PLANTED_TOKEN: 'leaky-value-77xq9' });
    writeBot(world, 'leaky', '---\nid: leaky\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nLog in with leaky-value-77xq9.\n');
    const outcome = await runBot(world.input('leaky'));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'body-secret' });
    const evidence = evidenceOf(world, outcome.runId as string);
    expect(evidence.branch).toBeNull();
    expect(evidence.worktreePath).toBeNull();
  });

  it('parked prompt gains the line', async () => {
    const world = botWorld({ SPECKIT_WORKTREE_BASE: tempDir('bots-wt-base-') });
    writeBot(world, 'park-edit', PARK_EDIT_BOT);
    const parked = await runBot(world.input('park-edit', { senders: {} }));
    if (parked.kind !== 'awaiting-decision') throw new Error(`expected a parked run, got ${parked.kind}`);
    const parkedEvidence = evidenceOf(world, parked.runId);
    const tree = parkedEvidence.worktreePath as string;
    const item = readNeedsYouItem(world.stateRoot, IDENTITY, parked.itemId);
    if (!item.ok) throw new Error(item.reason);
    // A prompt parked before the line existed carries no working-place line at all.
    const stripped = item.value.prompt.split('\n').filter((line) => !line.startsWith(WORKING_PLACE_PREFIX)).join('\n');
    expect(stripped).not.toBe(item.value.prompt);
    writeNeedsYouItem(world.stateRoot, answeredAs(item.value, 'keep it', { prompt: stripped }));

    const resumed = await runBot(world.input('park-edit', { senders: {}, request: { kind: 'resume', requestId: 'rq-resume', itemId: parked.itemId } }));
    expect(resumed.kind, JSON.stringify(resumed)).toBe('completed');
    const resumedEvidence = evidenceOf(world, resumed.runId as string);
    expect(resumedEvidence.worktreePath).toBe(tree);
    const line = workingPlaceLine({ path: tree, branch: parkedEvidence.branch, runFolder: resumedEvidence.runFolder });
    const prompt = stubReceipt(world, resumed.runId as string)?.prompt ?? '';
    expect(placeLines(prompt)).toEqual([line]);
    const lines = prompt.split('\n');
    expect(lines[lines.findIndex((entry) => entry.startsWith('Bound spec folder: ')) + 1]).toBe(line);
  }, 90_000);

  it('parked prompt same path', async () => {
    const world = botWorld();
    approveBots(world);
    const prompt = 'Bound spec folder: specs/demo/001-tidy.\n' + workingPlaceLine({ path: world.checkoutRoot, branch: 'an-old-branch', runFolder: '/old/run/folder' }) + '\n\nTidy the notes folder.';
    writeNeedsYouItem(world.stateRoot, item(world, { prompt, answer: { text: 'keep them', answeredAt: new Date().toISOString() } }));
    const outcome = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'rq-resume', itemId: 'parked-1' } }));
    expect(outcome.kind).toBe('completed');
    const evidence = evidenceOf(world, outcome.runId as string);
    const line = workingPlaceLine({ path: world.checkoutRoot, branch: checkoutBranchOf(world.checkoutRoot), runFolder: evidence.runFolder });
    const seen = stubReceipt(world, outcome.runId as string)?.prompt ?? '';
    expect(placeLines(seen)).toEqual([line]);
    expect(seen).not.toContain('/old/run/folder');
    expect(seen).not.toContain('an-old-branch');
  });

  it('parked prompt another path', async () => {
    const world = botWorld();
    approveBots(world);
    const elsewhere = workingPlaceLine({ path: join(tempDir('bots-elsewhere-'), 'old-tree'), branch: 'main', runFolder: '/old/run/folder' });
    const prompt = 'Bound spec folder: specs/demo/001-tidy.\n' + elsewhere + '\n\nTidy the notes folder.';
    writeNeedsYouItem(world.stateRoot, item(world, { prompt, answer: { text: 'keep them', answeredAt: new Date().toISOString() } }));
    const outcome = await runBot(world.input('manual-ok', { request: { kind: 'resume', requestId: 'rq-resume', itemId: 'parked-1' } }));
    expect(outcome).toMatchObject({ kind: 'refused', cause: 'resume-item-invalid', detail: 'the parked prompt names another working place' });
    expect(stubRunCount(world)).toBe(0);
    const written = JSON.parse(readFileSync(recordFile(world.stateRoot, IDENTITY, outcome.runId as string), 'utf8')) as RunRecord;
    expect(written.exit.reason).toBe('resume-item-invalid');
  });
});
