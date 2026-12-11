// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Run Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// What the `run` verb accepts and what its usage text promises. The slot a
// scheduled fire accounts belongs to the installed job alone, so a hand-typed
// `--schedule-index` must never reach slot accounting.

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { userInfo } from 'node:os';
import { dirname, join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { classifyAction, clipAction } from '../lib/action-kind.js';
import { decideApproval } from '../lib/approval-ladder.js';
import { PINNED_IDENTITY_ENV } from '../lib/identity.js';
import { defaultSeams, installSchedule, readInstallRecord } from '../lib/installer.js';
import { buildBotLabel } from '../lib/label.js';
import { botMemoryFile, readMemoryFile, sharedMemoryFile } from '../lib/memory.js';
import { needsYouExpiry, needsYouState, readNeedsYouItem, writeNeedsYouItem } from '../lib/needs-you.js';
import { renderBotPlist, SCHEDULED_FIRE_ENV } from '../lib/plist-render.js';
import { requestIdFor } from '../lib/request-record.js';
import { EMPTY_ROUTINE_STATE, FATIGUE_QUESTION, readRoutineState, recordLastRun, routineStateFile, writeRoutineState } from '../lib/routine-state.js';
import { writeRunRecord } from '../lib/run-record.js';
import { EXIT_CODES, newRunId, runBot } from '../lib/runner.js';
import { proposalFile } from '../lib/skill-proposal.js';
import { recordScheduledFire } from '../lib/slot-accounting.js';
import { drainBackoffFile, identityStatePaths, installFile, PINNED_STATE_ROOT_ENV, slotSnapshotFile, writeStateFile } from '../lib/state-root.js';
import { readSwitch, setSwitch } from '../lib/switches.js';
import { drain, entries, queueOf, records, writeItem } from './queue-support.js';
import {
  approveBots,
  botWorld,
  BOTS_CLI,
  commitAll,
  filesUnder,
  IDENTITY,
  runCli,
  stubReceipt,
  stubRunCount,
  writeBot,
} from './runner-support.js';
import { writeRecord } from './status-support.js';
import { cleanupTemp, REAL_CHECKOUT, tempDir, writeConfig } from './support.js';

import type { InstallerSeams } from '../lib/installer.js';
import type { NeedsYouGrant, NeedsYouItem } from '../lib/needs-you.js';
import type { RunRecord } from '../lib/run-record.js';
import type { BotWorld } from './runner-support.js';

afterEach(cleanupTemp);

const RUN_REFERENCE = resolve(import.meta.dirname, '..', '..', 'skilled-bot-execution', 'references', 'run-queue-and-answer.md');

describe('bots run refusal output', () => {
  const { describeOutcome } = createRequire(import.meta.url)(BOTS_CLI) as {
    describeOutcome: (id: string, outcome: { kind: 'refused'; cause: string; detail: string | null }) => string;
  };

  it('uses the actionable refusal prose for identity and linked-worktree refusals', () => {
    expect(describeOutcome('nosuchbot', { kind: 'refused', cause: 'identity-unknown', detail: 'identity-unknown' })).toBe(
      'bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote',
    );
    expect(describeOutcome('badbot', { kind: 'refused', cause: 'run-folder-refused', detail: 'skilled-tree-is-worktree' })).toBe(
      'bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json',
    );
    expect(describeOutcome('badbot', { kind: 'refused', cause: 'definition-missing', detail: '/repo/bots/badbot/BOT.md' })).toBe(
      'bots: badbot refused before dispatch (definition-missing): /repo/bots/badbot/BOT.md',
    );
  });

  it('prints the linked-worktree refusal through the run CLI', () => {
    const world = botWorld();
    commitAll(world.skilledTree);
    const linkedTree = join(world.home, 'linked-skilled-tree');
    execFileSync('git', ['-C', world.skilledTree, 'worktree', 'add', '--detach', linkedTree], {
      env: world.env,
      stdio: 'ignore',
    });
    world.skilledTree = linkedTree;

    const refused = runCli(world, ['run', 'manual-ok']);
    expect(refused.status).toBe(EXIT_CODES.refused);
    expect(refused.stdout).toBe('');
    expect(refused.stderr.trim()).toBe(
      'bots: run-folder-refused: the Skilled tree is a linked worktree; pass ' +
        '--skilled-tree <primary checkout> or set "skilledTree" in bots/config.json',
    );
  });
});

describe('bots run --schedule-index', () => {
  it('refuses a hand-typed schedule index as a usage error and leaves slot accounting untouched', () => {
    const world = botWorld();
    const refused = runCli(world, ['run', 'manual-ok', '--schedule-index', '0']);
    expect(refused.status).toBe(EXIT_CODES.usage);
    expect(refused.stderr).toContain('--schedule-index');
    expect(existsSync(slotSnapshotFile(world.stateRoot, IDENTITY, 'manual-ok', 0))).toBe(false);
    expect(stubRunCount(world)).toBe(0);
  });

  it('accepts the schedule index under the marker the installed job file carries', () => {
    const rendered = renderBotPlist({
      label: 'com.skilled.bots.acme.tool.manual-ok.0',
      interpreter: process.execPath,
      runnerPath: BOTS_CLI,
      botId: 'manual-ok',
      scheduleIndex: 0,
      checkoutRoot: '/tmp/checkout',
      skilledTree: '/tmp/skilled',
      translation: { kind: 'interval', startInterval: 300 },
      logPath: '/tmp/agent.log',
    });
    if (!rendered.ok) throw new Error(rendered.reason);
    expect(rendered.value).toContain(`<key>${SCHEDULED_FIRE_ENV}</key>`);

    const world = botWorld({ [SCHEDULED_FIRE_ENV]: '1' });
    const fired = runCli(world, ['run', 'manual-ok', '--schedule-index', '0']);
    // Past the usage check, the runner itself decides; this bot has no cron trigger to account.
    expect(fired.status).toBe(EXIT_CODES.refused);
    expect(fired.stderr).toContain('refused before dispatch');
  });
});

describe('the job values inside a run', () => {
  it('keeps the fire marker and the pinned values away from the child and the precheck', async () => {
    const jobValues = { [SCHEDULED_FIRE_ENV]: '1', [PINNED_STATE_ROOT_ENV]: '/tmp/pinned-root', [PINNED_IDENTITY_ENV]: IDENTITY };
    const world = botWorld(jobValues);
    const seen = `${world.home}/precheck-vars.txt`;
    writeBot(world, 'vars-probe', ['---', 'id: vars-probe', 'trigger: {kind: manual}', 'runtime: {kind: cli-codex}', 'isolation: shared', `precheck: "printenv > ${seen}"`, '---', 'Report the notes.', ''].join('\n'));
    // The run resolves without the values, so only what reaches the child is under test.
    const resolveEnv: NodeJS.ProcessEnv = { ...world.env };
    for (const key of Object.keys(jobValues)) delete resolveEnv[key];
    const outcome = await runBot(world.input('vars-probe', { resolveEnv }));
    expect(outcome.kind).toBe('completed');
    const childVars = stubReceipt(world, outcome.runId as string)?.env ?? {};
    const precheckVars = readFileSync(seen, 'utf8');
    // Both captures hold the admitted keys, so an absence below is a filter, not an empty read.
    expect(Object.keys(childVars)).toContain('PATH');
    expect(precheckVars).toContain('PATH=');
    for (const key of Object.keys(jobValues)) {
      expect(Object.keys(childVars), key).not.toContain(key);
      expect(precheckVars, key).not.toContain(`${key}=`);
    }
  }, 60_000);
});

describe('bots run usage text', () => {
  it('never says a run always works in the shared checkout, since a worktree bot runs in its own tree', () => {
    const { USAGE } = createRequire(import.meta.url)(BOTS_CLI) as { USAGE: string };
    const runUsage = USAGE.slice(USAGE.indexOf('  run <id>'), USAGE.indexOf('  disable <id>'));
    const runRow = readFileSync(RUN_REFERENCE, 'utf8').split('\n').find((line) => line.startsWith('| `bots run <id>`')) ?? '';
    for (const text of [runUsage, runRow]) {
      expect(text).toContain('shared checkout');
      expect(text).toMatch(/worktree/);
    }
  });
});

describe('bots argument refusals', () => {
  const { parseArgs } = createRequire(import.meta.url)(BOTS_CLI) as {
    parseArgs: (argv: string[]) => { help?: boolean; error?: string };
  };

  it('refuses enqueue given both --event-id and --key, which the usage offers as one or the other', () => {
    expect(parseArgs(['enqueue', 'one', '--source', 'manual', '--event-id', 'e', '--key', 'k'])).toEqual({
      error: 'enqueue takes --event-id or --key, not both',
    });
    expect(parseArgs(['enqueue', 'one', '--source', 'manual', '--key', 'k']).error).toBeUndefined();
  });

  it('refuses --as on channel setup --remove, which names no operator', () => {
    expect(parseArgs(['channel', 'setup', 'telegram', '--remove', '--as', 'alice'])).toEqual({
      error: 'channel setup --remove takes no --as',
    });
  });

  it('refuses every flag channel setup --remove would drop', () => {
    for (const [flag, value] of [['--secret', 'tg'], ['--tunnel', 'quick'], ['--hostname', 'bots.example.com']]) {
      expect(parseArgs(['channel', 'setup', 'whatsapp', '--remove', flag, value]), flag).toEqual({
        error: `channel setup --remove takes no ${flag}`,
      });
    }
  });

  it('refuses the flags the channel roster, drain and listen verbs never read', () => {
    expect(parseArgs(['channel', 'roster', 'add', 'alice', '--as', 'bob'])).toEqual({ error: 'channel roster takes no --as' });
    expect(parseArgs(['channel', 'roster', 'list', '--secret', 'tg'])).toEqual({ error: 'channel roster takes no --secret' });
    for (const flag of ['--role', '--secret', '--as']) {
      const value = flag === '--role' ? 'owner' : 'alice';
      expect(parseArgs(['channel', 'drain', flag, value]), flag).toEqual({ error: `channel drain takes no ${flag}` });
      expect(parseArgs(['channel', 'listen', 'telegram', flag, value]), flag).toEqual({
        error: `channel listen takes no ${flag}`,
      });
    }
  });

  it('reports an unknown verb even when --help follows it', () => {
    expect(parseArgs(['badverb', '--help'])).toEqual({ error: 'unknown verb: badverb' });
    expect(parseArgs(['run', '--help'])).toEqual({ help: true });
    expect(parseArgs(['--help'])).toEqual({ help: true });
  });

  it('exits 2 without the usage when --help follows an unknown verb', () => {
    const typo = spawnSync(process.execPath, [BOTS_CLI, 'badverb', '--help'], { encoding: 'utf8' });
    expect(typo.status).toBe(2);
    expect(typo.stderr).toContain('unknown verb: badverb');
    expect(typo.stdout).not.toContain('  run <id>');
    const known = spawnSync(process.execPath, [BOTS_CLI, 'run', '--help'], { encoding: 'utf8' });
    expect(known.status).toBe(0);
    expect(known.stdout).toContain('  run <id>');
  });
});

// ───────────────────────────────────────────────────────────────────
// ACTIVITY, INBOX, ANSWER AND THE FULL-ACCESS GRANT
// ───────────────────────────────────────────────────────────────────

const INBOX_FIXTURE_FILE = join(
  REAL_CHECKOUT,
  'specs',
  'system-skilled-bots',
  '003-openbot-parity-build',
  '001-activity-and-actor',
  'design',
  'fixtures',
  'inbox-all.json',
);

interface FixtureAnswer {
  text: string;
  answeredAt: string;
  by?: string | null;
  scope?: 'once' | 'deny';
}

interface FixtureItem {
  id: string;
  runId: string;
  botId: string;
  identity: string;
  question: string;
  options: string[] | null;
  createdAt: string;
  expiresAt: string;
  evidence: string[];
  prompt: string;
  specFolder: string | null;
  answer: FixtureAnswer | null;
  resumeRequestId: string | null;
}

interface FixtureRow {
  id: string;
  botId: string;
  kind: string | null;
  question: string;
  state: 'open' | 'answered' | 'expired';
  at: string;
  options: string[] | null;
  createdAt: string;
  expiresAt: string;
  answer: FixtureAnswer | null;
  grants: null;
}

interface FixturePayload {
  version: number;
  items: FixtureRow[];
}

interface InboxFixture {
  clock: string;
  items: FixtureItem[];
  expectDefault: FixturePayload;
  expectAll: FixturePayload;
}

const INBOX_FIXTURE = JSON.parse(readFileSync(INBOX_FIXTURE_FILE, 'utf8')) as InboxFixture;

// A spawned CLI reads the real clock and takes no clock option, so every
// instant moves by one offset and each item keeps the state the fixture means.
const CLOCK_OFFSET_MS = Math.round((Date.now() - Date.parse(INBOX_FIXTURE.clock)) / 1000) * 1000;

/** The first line of a command's stderr, which is the refusal it printed. */
function firstLine(text: string): string {
  return text.split('\n')[0] ?? '';
}

function shiftedInstant(value: string): string {
  return new Date(Date.parse(value) + CLOCK_OFFSET_MS).toISOString();
}

function shiftedAnswer(answer: FixtureAnswer | null): FixtureAnswer | null {
  return answer === null ? null : { ...answer, answeredAt: shiftedInstant(answer.answeredAt) };
}

function shiftedItem(item: FixtureItem): NeedsYouItem {
  return {
    ...item,
    identity: IDENTITY,
    createdAt: shiftedInstant(item.createdAt),
    expiresAt: shiftedInstant(item.expiresAt),
    answer: shiftedAnswer(item.answer),
  };
}

function shiftedRow(row: FixtureRow): FixtureRow {
  return {
    ...row,
    at: shiftedInstant(row.at),
    createdAt: shiftedInstant(row.createdAt),
    expiresAt: shiftedInstant(row.expiresAt),
    answer: shiftedAnswer(row.answer),
    grants: null,
  };
}

function shiftedPayload(payload: FixturePayload): FixturePayload {
  return { version: payload.version, items: payload.items.map(shiftedRow) };
}

/** Write the fixture's three items into a world, under the world's own identity. */
function writeInboxFixture(world: BotWorld): void {
  for (const item of INBOX_FIXTURE.items) {
    const written = writeNeedsYouItem(world.stateRoot, shiftedItem(item));
    if (!written.ok) throw new Error(written.reason);
  }
}

/** Give a checkout the runner and the installed runtime an install preflight looks for. */
function addRunnerTree(checkoutRoot: string): void {
  mkdirSync(join(checkoutRoot, '.skilled', 'bin'), { recursive: true });
  writeFileSync(join(checkoutRoot, '.skilled', 'bin', 'bots.cjs'), '// runner stand-in\n');
  const tsx = join(checkoutRoot, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'node_modules', 'tsx');
  mkdirSync(tsx, { recursive: true });
  writeFileSync(join(tsx, 'package.json'), '{}');
}

/** A temp agents folder and an in-memory scheduler, so no install reaches the real one. */
function installerSeams(agentsDir: string): Partial<InstallerSeams> {
  return {
    agentsDir,
    accountHome: tempDir('bots-account-'),
    domain: 'gui/501',
    launchctl: (args) =>
      args[0] === 'print-disabled'
        ? { status: 0, stdout: 'disabled services = {\n}\n', stderr: '' }
        : { status: 113, stdout: '', stderr: 'Could not find service' },
    plutil: defaultSeams().plutil,
    checker: () => ({ exitCode: 0, lines: ['PASS: stub: checker stubbed'] }),
  };
}

/** Write one open item carrying a grant, so the grant's own columns can be read back. */
function writeGrantedItem(world: BotWorld, botId: string, question: string, grants: NeedsYouGrant | null): NeedsYouItem {
  const created = new Date();
  const id = newRunId(created);
  const item: NeedsYouItem = {
    id,
    runId: id,
    botId,
    identity: IDENTITY,
    question,
    options: null,
    createdAt: created.toISOString(),
    expiresAt: needsYouExpiry(created, 7),
    evidence: [],
    prompt: 'The parked prompt.',
    specFolder: null,
    answer: null,
    resumeRequestId: null,
    grants,
  };
  const written = writeNeedsYouItem(world.stateRoot, item);
  if (!written.ok) throw new Error(written.reason);
  return item;
}

describe('bots activity', () => {
  it('refuses an id and an unknown option', () => {
    const world = botWorld();
    const withId = runCli(world, ['activity', 'extra']);
    expect(withId.status).toBe(2);
    expect(firstLine(withId.stderr)).toBe('bots: activity takes no id');

    const withAll = runCli(world, ['activity', '--all']);
    expect(withAll.status).toBe(2);
    expect(firstLine(withAll.stderr)).toBe('bots: activity takes no --all');

    const empty = runCli(world, ['activity']);
    expect(empty.status).toBe(0);
    expect(empty.stdout).toContain('bots: no activity');
  }, 60_000);
});

describe('bots inbox', () => {
  it('prints the answered item under --all', () => {
    const world = botWorld();
    writeInboxFixture(world);

    const open = runCli(world, ['inbox', '--json']);
    expect(open.status).toBe(0);
    expect(JSON.parse(open.stdout)).toEqual(shiftedPayload(INBOX_FIXTURE.expectDefault));

    const all = runCli(world, ['inbox', '--json', '--all']);
    expect(all.status).toBe(0);
    const payload = JSON.parse(all.stdout) as FixturePayload;
    expect(payload).toEqual(shiftedPayload(INBOX_FIXTURE.expectAll));
    const digest = payload.items.find((item) => item.botId === 'digest');
    expect(digest?.state).toBe('answered');
    expect(digest?.answer?.by).toBe('ada');

    const digestItem = INBOX_FIXTURE.items.find((item) => item.botId === 'digest');
    if (digestItem?.answer == null) throw new Error('the fixture holds no answered digest item');
    const text = runCli(world, ['inbox', '--all']);
    expect(text.status).toBe(0);
    // The fixture items carry no grant, so the three grant columns read as dashes.
    expect(text.stdout).toContain(`answered\t${digestItem.id}\tdigest\t-\t-\t-\tcreated `);
    expect(text.stdout).toContain(`\tanswered ${shiftedInstant(digestItem.answer.answeredAt)} by ada scope once`);
  }, 60_000);

  it('prints the grant on the item line and its json row', () => {
    const world = botWorld();
    const born: NeedsYouGrant = { kind: 'post', action: 'Ship the release?', rung: 'kind', scope: null, grantedBy: null, grantedAt: null };
    const granted = writeGrantedItem(world, 'manual-ok', 'Ship the release?', born);
    const bare = writeGrantedItem(world, 'manual-ok', 'Ship the release?', null);

    const text = runCli(world, ['inbox']);
    expect(text.status).toBe(0);
    const lines = text.stdout.split('\n');
    expect(lines).toContain(`open\t${granted.id}\tmanual-ok\tpost\tkind\t-\tcreated ${granted.createdAt}\texpires ${granted.expiresAt}`);
    expect(lines).toContain(`open\t${bare.id}\tmanual-ok\t-\t-\t-\tcreated ${bare.createdAt}\texpires ${bare.expiresAt}`);

    const json = runCli(world, ['inbox', '--json']);
    expect(json.status).toBe(0);
    const payload = JSON.parse(json.stdout) as { version: number; items: Record<string, unknown>[] };
    expect(payload.items.find((row) => row.id === granted.id)?.grants).toEqual(born);
    expect(payload.items.find((row) => row.id === bare.id)?.grants).toBeNull();

    // A NO with no scope records deny, so the answered item's grant names the scope it granted.
    const answered = runCli(world, ['answer', granted.id, 'no']);
    expect(answered.status).toBe(0);
    const all = runCli(world, ['inbox', '--all']);
    expect(all.status).toBe(0);
    expect(all.stdout.split('\n').some((line) => line.startsWith(`answered\t${granted.id}\tmanual-ok\tpost\tkind\tdeny\t`))).toBe(true);
  }, 60_000);
});

describe('bots routines', () => {
  it('lists the routines and their switches', () => {
    const world = botWorld();
    writeBot(world, 'digest', ['---', 'id: digest', 'routine:', '  what: the morning digest', '  starts:', '    - {kind: cron, expression: "15 */6 * * *"}', '  does: tell', '  until: the digest is sent', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Summarize the commits.', ''].join('\n'));
    writeBot(world, 'nightly-report', ['---', 'id: nightly-report', 'routine:', '  what: the nightly report', '  starts:', '    - {kind: cron, expression: "0 2 * * *"}', '  does: act', '  until: the report is filed', '  until_check: test -f reports/nightly.md', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Write the nightly report.', ''].join('\n'));

    // The fixture bots carry no routine block, so none of them is a row.
    const listed = runCli(world, ['routines']);
    expect(listed.status).toBe(0);
    expect(listed.stdout).toBe('digest\tthe morning digest\tevery 6h\ttell\tthe digest is sent\t-\tenabled\tstreak 0\nnightly-report\tthe nightly report\tdaily 02:00\tact\tthe report is filed\t-\tenabled\tstreak 0\n');

    setSwitch(world.stateRoot, IDENTITY, 'nightly-report', 'paused');
    writeRecord(world.stateRoot, {
      identity: IDENTITY,
      botId: 'nightly-report',
      runId: 'fail-1',
      dispatchedAt: new Date(Date.now() - 60_000).toISOString(),
      repositoryPath: world.checkoutRoot,
      exit: { reason: 'crash', class: 'environment', needsYouItemId: null, refusal: null },
    });

    const json = runCli(world, ['routines', '--json']);
    expect(json.status).toBe(0);
    expect(json.stderr).not.toContain('read failed');
    const payload = JSON.parse(json.stdout) as { version: number; routines: Record<string, unknown>[] };
    expect(payload.version).toBe(1);
    expect(payload.routines).toHaveLength(2);
    expect(payload.routines.map((row) => row.botId)).toEqual(['digest', 'nightly-report']);
    for (const row of payload.routines) {
      expect(Object.keys(row)).toEqual(['botId', 'what', 'starts', 'does', 'until', 'untilMetAt', 'failureStreak', 'nextFireAt', 'lastRun', 'lastFire', 'missed', 'switch']);
    }
    expect(payload.routines[0].starts).toEqual([{ kind: 'cron', expression: '15 */6 * * *', summary: 'every 6h' }]);
    expect(payload.routines[1]).toMatchObject({ switch: 'paused', failureStreak: 1, untilMetAt: null, does: 'act' });

    // A state file that does not read is named on stderr and never hides the row.
    const damaged = routineStateFile(world.stateRoot, IDENTITY, 'digest');
    mkdirSync(dirname(damaged), { recursive: true });
    writeFileSync(damaged, '{bad');
    const damagedRun = runCli(world, ['routines']);
    expect(damagedRun.status).toBe(0);
    expect(damagedRun.stdout.trimEnd().split('\n')).toHaveLength(2);
    expect(damagedRun.stderr).toContain('bots: read failed: routine state digest');

    expect(runCli(world, ['routines', 'extra']).status).toBe(2);
  }, 60_000);
});

// ───────────────────────────────────────────────────────────────────
// THE ROUTINE CLOCK AND THE SCHEDULE PREVIEW
// ───────────────────────────────────────────────────────────────────

/** The digest routine the clock and text-row tests start from. */
const DIGEST_ROUTINE = ['---', 'id: digest', 'routine:', '  what: the morning digest', '  starts:', '    - {kind: cron, expression: "15 */6 * * *"}', '  does: tell', '  until: the digest is sent', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Summarize the commits.', ''].join('\n');

/** The routine row fields this section reads, as `routines --json` prints them. */
interface RoutineRow {
  botId: string;
  failureStreak: number;
  nextFireAt: string | null;
  lastRun: { runId: string; outcome: string } | null;
  lastFire: { firedAt: string } | null;
  missed: { count: number } | null;
}

/** Write one install record the way an install leaves it, so the routines view reads a next fire from it. */
function writeInstall(stateRoot: string, identity: string, botId: string, expression: string): void {
  const label = buildBotLabel(identity, botId, 0);
  if (!label.ok) throw new Error(`label ${botId}: ${label.reason}`);
  const path = installFile(stateRoot, identity, botId);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, JSON.stringify({
    schemaVersion: 1,
    agent: 'bot',
    botId,
    identity,
    checkoutRoot: '/tmp/checkout',
    labels: [label.value],
    plistPaths: [],
    interpreter: process.execPath,
    plistRunnerPath: resolve(stateRoot, 'bots.cjs'),
    repoRunnerPath: resolve(stateRoot, 'bots.cjs'),
    repoRunnerRealPath: resolve(stateRoot, 'bots.cjs'),
    treeRoot: resolve(stateRoot, 'skilled'),
    skilledTree: resolve(stateRoot, 'skilled'),
    skilledKind: 'repository',
    pinCommit: null,
    schedule: { expression, scheduleIndex: 0 },
    hold: null,
    installedAt: new Date().toISOString(),
    enabledAt: null,
  }));
}

describe('IO-11 routines show their clock', () => {
  it('prints a next fire later than now and the last run after one fire', () => {
    const world = botWorld();
    writeBot(world, 'digest', DIGEST_ROUTINE);
    writeInstall(world.stateRoot, IDENTITY, 'digest', '15 */6 * * *');

    const firedAt = new Date(Date.now() - 60_000);
    const fire = recordScheduledFire({
      stateRoot: world.stateRoot,
      identity: IDENTITY,
      botId: 'digest',
      scheduleIndex: 0,
      trigger: { kind: 'cron', expression: '15 */6 * * *' },
      firedAt,
      runId: 'clock-1',
      summaryCap: 100,
    });
    if (!fire.ok) throw new Error(fire.reason);

    // The record carries what the fire stood for, so the missed slots read as a count and never as unknown.
    const record = writeRecord(world.stateRoot, {
      identity: IDENTITY,
      botId: 'digest',
      runId: 'clock-1',
      dispatchedAt: firedAt.toISOString(),
      repositoryPath: world.checkoutRoot,
      exit: { reason: 'converged', class: null, needsYouItemId: null, refusal: null },
      skippedSlots: fire.value.skippedSlots,
    });
    const lastRun = recordLastRun(world.stateRoot, IDENTITY, 'digest', record);
    if (!lastRun.ok) throw new Error(lastRun.reason);

    const listed = runCli(world, ['routines', '--json']);
    expect(listed.status).toBe(0);
    const payload = JSON.parse(listed.stdout) as { routines: RoutineRow[] };
    const row = payload.routines.find((entry) => entry.botId === 'digest');
    if (row === undefined) throw new Error('the digest row is missing');

    expect(Date.parse(row.nextFireAt ?? '')).toBeGreaterThan(Date.now());
    expect(row.lastRun).toMatchObject({ runId: 'clock-1', outcome: 'completed' });
    expect(row.lastFire?.firedAt).toBe(firedAt.toISOString());
    expect(row.missed).not.toBeNull();
    expect(typeof row.missed?.count).toBe('number');
  }, 60_000);

  it('shows no next fire for an event start or an uninstalled cron start', () => {
    const world = botWorld();
    writeBot(world, 'ticket-triage', ['---', 'id: ticket-triage', 'routine:', '  what: the ticket triage', '  starts:', '    - {kind: event, source: clickup, events: [taskCreated]}', '  does: act', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Triage the ticket the event names.', ''].join('\n'));
    writeBot(world, 'nightly-report', ['---', 'id: nightly-report', 'routine:', '  what: the nightly report', '  starts:', '    - {kind: cron, expression: "0 2 * * *"}', '  does: act', '  until: the report is filed', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Write the nightly report.', ''].join('\n'));

    // A bot moved from a cron trigger to an event routine keeps its old install record, and still has no next fire.
    writeInstall(world.stateRoot, IDENTITY, 'ticket-triage', '0 2 * * *');
    const listed = runCli(world, ['routines', '--json']);
    expect(listed.status).toBe(0);
    expect(listed.stderr).not.toContain('read failed');
    const payload = JSON.parse(listed.stdout) as { routines: RoutineRow[] };
    expect(payload.routines.map((row) => row.botId)).toEqual(['nightly-report', 'ticket-triage']);
    for (const row of payload.routines) {
      expect(row).toMatchObject({ nextFireAt: null, lastRun: null, lastFire: null, missed: null });
    }

    const text = runCli(world, ['routines']);
    expect(text.status).toBe(0);
    const lines = text.stdout.trimEnd().split('\n');
    for (const botId of ['nightly-report', 'ticket-triage']) {
      expect(lines.some((line) => line.startsWith(`${botId}\t`))).toBe(true);
    }
  }, 60_000);

  it('reads a last run missing its instant or outcome as null', () => {
    const world = botWorld();
    writeBot(world, 'digest', DIGEST_ROUTINE);
    const file = routineStateFile(world.stateRoot, IDENTITY, 'digest');
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify({ schemaVersion: 1, lastRunId: 'r1' }));

    const listed = runCli(world, ['routines', '--json']);
    expect(listed.status).toBe(0);
    const payload = JSON.parse(listed.stdout) as { routines: RoutineRow[] };
    const row = payload.routines.find((entry) => entry.botId === 'digest');
    if (row === undefined) throw new Error('the digest row is missing');
    expect(row.lastRun).toBeNull();
  }, 60_000);
});

describe('IO-08 routines text row', () => {
  it('prints the routine instruction', () => {
    const world = botWorld();
    writeBot(world, 'digest', DIGEST_ROUTINE);

    const listed = runCli(world, ['routines']);
    expect(listed.status).toBe(0);
    expect(listed.stdout).toContain('\tthe morning digest\t');
  }, 60_000);
});

describe('IO-21 routines read the repository threshold', () => {
  it('stops the streak at the configured threshold', () => {
    const world = botWorld();
    writeBot(world, 'digest', DIGEST_ROUTINE);
    // botWorld writes the config with the identity alone, so the threshold is added here.
    writeConfig(world.checkoutRoot, { identity: IDENTITY, fatigueThreshold: 2 });

    for (const minutes of [1, 2, 3]) {
      writeRecord(world.stateRoot, {
        identity: IDENTITY,
        botId: 'digest',
        runId: `threshold-${minutes}`,
        dispatchedAt: new Date(Date.now() - minutes * 60_000).toISOString(),
        repositoryPath: world.checkoutRoot,
        exit: { reason: 'crash', class: 'environment', needsYouItemId: null, refusal: null },
      });
    }

    const listed = runCli(world, ['routines', '--json']);
    expect(listed.status).toBe(0);
    const payload = JSON.parse(listed.stdout) as { routines: RoutineRow[] };
    const row = payload.routines.find((entry) => entry.botId === 'digest');
    if (row === undefined) throw new Error('the digest row is missing');
    // With the default threshold the streak would read 3.
    expect(row.failureStreak).toBe(2);
  }, 60_000);
});

describe('IO-18 schedule preview', () => {
  it('prints five weekday slots at 09:00 with the zone and writes nothing', () => {
    const world = botWorld();
    writeBot(world, 'weekday', ['---', 'id: weekday', 'routine:', '  what: the weekday standup', '  starts:', '    - {kind: cron, expression: "0 9 * * 1-5"}', '  does: act', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Post the standup note.', ''].join('\n'));

    const preview = runCli(world, ['schedule', 'preview', 'weekday']);
    expect(preview.status).toBe(0);
    const lines = preview.stdout.trimEnd().split('\n');
    expect(lines[0]?.startsWith('bots: weekday fires ')).toBe(true);
    expect(lines[0]?.endsWith(` in ${Intl.DateTimeFormat().resolvedOptions().timeZone}`)).toBe(true);
    expect(lines.slice(1, 6)).toHaveLength(5);
    for (const line of lines.slice(1, 6)) {
      expect(line).toMatch(/^  \d{4}-\d{2}-\d{2} (Mon|Tue|Wed|Thu|Fri) 09:00$/);
    }
    expect(existsSync(installFile(world.stateRoot, IDENTITY, 'weekday'))).toBe(false);
  }, 60_000);

  it('says when fewer than five fire times exist', () => {
    const world = botWorld();
    writeBot(world, 'never', ['---', 'id: never', 'routine:', '  what: the never run', '  starts:', '    - {kind: cron, expression: "0 0 30 2 *"}', '  does: act', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Nothing to do.', ''].join('\n'));
    const none = runCli(world, ['schedule', 'preview', 'never']);
    expect(none.status).toBe(0);
    expect(none.stdout.split('\n')).toContain('bots: no fire time in the next five years');

    writeBot(world, 'leap', ['---', 'id: leap', 'routine:', '  what: the leap run', '  starts:', '    - {kind: cron, expression: "0 0 29 2 *"}', '  does: act', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Nothing else to do.', ''].join('\n'));
    const few = runCli(world, ['schedule', 'preview', 'leap']);
    expect(few.status).toBe(0);
    expect(few.stdout.split('\n').some((line) => /^bots: only [12] fire times? in the next five years$/.test(line))).toBe(true);
  }, 60_000);

  it('refuses a start that is not cron', () => {
    const world = botWorld();
    const refused = runCli(world, ['schedule', 'preview', 'manual-ok']);
    expect(refused.status).toBe(4);
    expect(firstLine(refused.stderr).startsWith('bots: schedule-not-cron: manual-ok has a manual start')).toBe(true);
    const drain = runCli(world, ['schedule', 'preview', 'drain']);
    expect(drain.status).toBe(4);
    expect(firstLine(drain.stderr)).toBe('bots: schedule-not-cron: drain has no bot schedule');
  }, 60_000);

  it('names a missing BOT.md as definition-missing', () => {
    const world = botWorld();
    const refused = runCli(world, ['schedule', 'preview', 'nosuchbot']);
    expect(refused.status).toBe(4);
    expect(firstLine(refused.stderr)).toBe('bots: read failed: nosuchbot BOT.md: definition-missing');
  }, 60_000);
});

describe('IO-37 schedule preview of several cron starts', () => {
  it('lists the merged slots of both starts in time order', () => {
    const world = botWorld();
    writeBot(world, 'twice', ['---', 'id: twice', 'routine:', '  what: the digest', '  starts:', '    - {kind: cron, expression: "0 18 * * *"}', '    - {kind: cron, expression: "0 9 * * *"}', '  does: tell', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Write the digest.', ''].join('\n'));

    const preview = runCli(world, ['schedule', 'preview', 'twice']);
    expect(preview.status).toBe(0);
    const lines = preview.stdout.trimEnd().split('\n');
    expect(lines[0]?.startsWith('bots: twice fires daily 18:00 and daily 09:00 (0 18 * * * and 0 9 * * *) in ')).toBe(true);
    const times = lines.slice(1, 6).map((line) => line.slice(-5));
    expect(times).toHaveLength(5);
    expect(new Set(times)).toEqual(new Set(['09:00', '18:00']));
    expect(lines.slice(1, 6).map((line) => line.trim())).toEqual([...lines.slice(1, 6).map((line) => line.trim())].sort());
  }, 60_000);
});

/** The grant the runtime writes on a fatigue item, so a test item matches what a stopped run leaves. */
function fatigueGrant(): NeedsYouGrant {
  const classified = classifyAction(FATIGUE_QUESTION);
  if (!classified.ok) throw new Error(classified.reason);
  return {
    kind: classified.value,
    action: clipAction(FATIGUE_QUESTION),
    rung: decideApproval({ kind: classified.value }).rung,
    scope: null,
    grantedBy: null,
    grantedAt: null,
  };
}

/** Write the fatigue item a stopped routine bot leaves, and stop the bot the way the streak did. */
function writeFatiguedCrash(world: BotWorld, now: Date): NeedsYouItem {
  const item: NeedsYouItem = {
    id: 'fatigue-1',
    runId: 'fatigue-1',
    botId: 'crash',
    identity: IDENTITY,
    question: FATIGUE_QUESTION,
    options: null,
    createdAt: now.toISOString(),
    expiresAt: needsYouExpiry(now, 7),
    evidence: [],
    prompt: 'Exit with a failure status.',
    specFolder: null,
    answer: null,
    resumeRequestId: null,
    grants: fatigueGrant(),
  };
  const written = writeNeedsYouItem(world.stateRoot, item);
  if (!written.ok) throw new Error(written.reason);
  const fatigued = writeRoutineState(world.stateRoot, IDENTITY, 'crash', { ...EMPTY_ROUTINE_STATE, fatiguedAt: now.toISOString(), fatigueItemId: item.id });
  if (!fatigued.ok) throw new Error(fatigued.reason);
  setSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled');
  return item;
}

describe('bots enable', () => {
  it('answers the fatigue item with a grant and no resume', () => {
    const world = botWorld();
    const now = new Date();
    const item = writeFatiguedCrash(world, now);
    setSwitch(world.stateRoot, IDENTITY, 'crash', 'completed');

    const enabled = runCli(world, ['enable', 'crash']);
    expect(enabled.status).toBe(0);
    expect(enabled.stdout).toContain('bots: crash no longer disabled');

    const answered = readNeedsYouItem(world.stateRoot, IDENTITY, 'fatigue-1');
    if (!answered.ok) throw new Error(answered.reason);
    expect(needsYouState(answered.value)).toBe('answered');
    expect(answered.value.answer?.text).toBe('enabled');
    expect(answered.value.resumeRequestId).toBe(requestIdFor('crash', 'fatigue-1'));
    // The answer's scope, actor and instant land on the grant in the same write.
    const answer = answered.value.answer;
    if (answer == null) throw new Error('the fatigue item carries no answer');
    expect(answered.value.grants?.kind).toBe('other');
    expect(answered.value.grants?.rung).toBe('bot');
    expect(answered.value.grants?.scope).toBe('once');
    expect(answered.value.grants?.grantedBy).toBe(answer.by);
    expect(answered.value.grants?.grantedAt).toBe(answer.answeredAt);
    // The answer is recorded and no resume is queued, so nothing waits on a run.
    // The root holds the request folders themselves, so only the folders are read.
    for (const [name, folder] of Object.entries(queueOf(world))) {
      if (name === 'root' || typeof folder !== 'string') continue;
      expect(entries(folder), name).toEqual([]);
    }

    const state = readRoutineState(world.stateRoot, IDENTITY, 'crash').state;
    expect(state.fatiguedAt).toBeNull();
    expect(state.fatigueItemId).toBeNull();
    expect(typeof state.enabledAt).toBe('string');
    expect(readSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled')).toBeNull();
    expect(readSwitch(world.stateRoot, IDENTITY, 'crash', 'completed')).toBeNull();

    const again = runCli(world, ['enable', 'crash']);
    expect(again.status).toBe(0);
    const after = readRoutineState(world.stateRoot, IDENTITY, 'crash').state;
    expect(after.fatiguedAt).toBeNull();
    expect(after.fatigueItemId).toBeNull();

    // A notice past its expiry is named and left unanswered, and the bot still enables.
    const eightDaysAgo = new Date(now.getTime() - 8 * 24 * 60 * 60 * 1000);
    const expired: NeedsYouItem = { ...item, id: 'fatigue-2', runId: 'fatigue-2', createdAt: eightDaysAgo.toISOString(), expiresAt: needsYouExpiry(eightDaysAgo, 7) };
    const writtenExpired = writeNeedsYouItem(world.stateRoot, expired);
    if (!writtenExpired.ok) throw new Error(writtenExpired.reason);
    const refatigued = writeRoutineState(world.stateRoot, IDENTITY, 'crash', { ...EMPTY_ROUTINE_STATE, fatiguedAt: now.toISOString(), fatigueItemId: 'fatigue-2' });
    if (!refatigued.ok) throw new Error(refatigued.reason);
    setSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled');

    const lapsed = runCli(world, ['enable', 'crash']);
    expect(lapsed.status).toBe(0);
    expect(lapsed.stderr).toContain('bots: item fatigue-2 expired; not answered');
    expect(readSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled')).toBeNull();
  }, 60_000);

  it('drops a queued resume before the next drain', async () => {
    const world = botWorld();
    writeFatiguedCrash(world, new Date());

    const answered = runCli(world, ['answer', 'fatigue-1', 'enabled']);
    expect(answered.status).toBe(0);
    expect(entries(queueOf(world).inbox)).toEqual([`${requestIdFor('crash', 'fatigue-1')}.json`]);

    // The enable answers the same item with no resume, so the queued one is dropped rather than left to run.
    const enabled = runCli(world, ['enable', 'crash']);
    expect(enabled.status).toBe(0);
    expect(entries(queueOf(world).inbox)).toEqual([]);

    const report = await drain(world);
    if (!report.ok) throw new Error(report.reason);
    expect(stubRunCount(world)).toBe(0);
    expect(records(world).some((record) => record.request.resumedItemId === 'fatigue-1')).toBe(false);
  }, 120_000);

  it('refuses the run routine-fatigued before enable', async () => {
    const world = botWorld();
    writeFatiguedCrash(world, new Date());

    const answered = runCli(world, ['answer', 'fatigue-1', 'enabled']);
    expect(answered.status).toBe(0);

    // The switch is still set, so the queued resume is refused before it dispatches anything.
    const report = await drain(world);
    if (!report.ok) throw new Error(report.reason);
    const resumed = records(world).find((record) => record.request.resumedItemId === 'fatigue-1');
    if (resumed === undefined) throw new Error('no record resumed the fatigue item');
    expect(resumed.exit.refusal?.cause).toBe('routine-fatigued');
    expect(stubRunCount(world)).toBe(0);
    expect(readSwitch(world.stateRoot, IDENTITY, 'crash', 'disabled')).not.toBeNull();
    const stored = readNeedsYouItem(world.stateRoot, IDENTITY, 'fatigue-1');
    if (!stored.ok) throw new Error(stored.reason);
    expect(needsYouState(stored.value)).toBe('answered');
  }, 120_000);
});

describe('bots answer', () => {
  it('refuses a foreign actor without a tty', () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok');
    const me = userInfo().username;
    const foreign = me === 'ada' ? 'grace' : 'ada';

    const refused = runCli(world, ['answer', item.id, 'yes', '--as', foreign]);
    expect(refused.status).toBe(2);
    expect(firstLine(refused.stderr)).toBe('bots: --as needs a tty');
    const stored = readNeedsYouItem(world.stateRoot, IDENTITY, item.id);
    if (!stored.ok) throw new Error(stored.reason);
    expect(stored.value.answer).toBeNull();

    const empty = runCli(world, ['answer', item.id, 'yes', '--as', '']);
    expect(empty.status).toBe(2);
    expect(firstLine(empty.stderr)).toBe('bots: option --as needs a value');

    const slash = runCli(world, ['answer', item.id, 'yes', '--as', 'a/b']);
    expect(slash.status).toBe(2);
    expect(firstLine(slash.stderr)).toBe('bots: --as takes a name');

    const conversation = runCli(world, ['answer', item.id, 'yes', '--scope', 'conversation']);
    expect(conversation.status).toBe(2);
    expect(firstLine(conversation.stderr)).toBe('bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always');

    const sometimes = runCli(world, ['answer', item.id, 'yes', '--scope', 'sometimes']);
    expect(sometimes.status).toBe(2);
    expect(firstLine(sometimes.stderr)).toBe('bots: --scope takes once, deny or always');

    const loose = runCli(world, ['answer', item.id, 'yes', '--expires', '1']);
    expect(loose.status).toBe(2);
    expect(firstLine(loose.stderr)).toBe('bots: --expires needs --scope always');
  }, 60_000);

  it('refuses a write from a bot child', () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok');

    const child = { ...world, env: { ...world.env, SKILLED_BOT_RUN_ID: 'r1' } };
    const refused = runCli(child, ['answer', item.id, 'yes']);
    expect(refused.status).toBe(2);
    expect(firstLine(refused.stderr)).toBe('bots: child-write-refused');
    const stored = readNeedsYouItem(world.stateRoot, IDENTITY, item.id);
    if (!stored.ok) throw new Error(stored.reason);
    expect(stored.value.answer).toBeNull();

    const session = { ...world, env: { ...world.env, AI_SESSION_CHILD: '1' } };
    const enable = runCli(session, ['enable', 'manual-ok']);
    expect(enable.status).toBe(2);
    expect(firstLine(enable.stderr)).toBe('bots: child-write-refused');

    const unknown = runCli(world, ['answer', '20991231T000000Z-deadbeef', 'yes']);
    expect(unknown.status).toBe(4);
    expect(firstLine(unknown.stderr)).toMatch(/^bots: item-unknown: /);
  }, 60_000);

  it('refuses every write verb from a bot child', () => {
    // Every write verb and write form refuses before the runtime loads, so the state root keeps what it held.
    const world = botWorld();
    const paused = setSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'paused');
    if (!paused.ok) throw new Error(paused.reason);
    const pausedBefore = readSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'paused');
    const before = filesUnder(world.stateRoot).sort();
    const child = { ...world, env: { ...world.env, SKILLED_BOT_RUN_ID: 'r1' } };
    const bare = 'bots: child-write-refused';
    const cases: Array<[string[], string]> = [
      [['run', 'manual-ok'], bare],
      [['disable', 'manual-ok'], bare],
      [['pause', 'manual-ok'], bare],
      [['resume', 'manual-ok'], bare],
      [['enqueue', 'manual-ok', '--source', 'manual', '--event-id', '1'], bare],
      [['drain'], bare],
      [['schedule', 'install', 'manual-ok'], bare],
      [['schedule', 'uninstall', 'manual-ok'], bare],
      [['schedule', 'preview', 'manual-ok'], bare],
      [['chat', 'manual-ok', '--message', 'hi'], 'bots: child-write-refused: chat runs no write inside a bot run'],
      [['status', '--rebuild'], 'bots: child-write-refused: status runs no write inside a bot run'],
      [['status', '--unregister', IDENTITY], 'bots: child-write-refused: status runs no write inside a bot run'],
      [['answer', 'x', 'yes', '--scope', 'always'], bare],
      [['grants', 'list'], 'bots: child-write-refused: grants is refused inside a bot run'],
      [['grants', 'revoke', 'manual-ok.send'], 'bots: child-write-refused: grants is refused inside a bot run'],
      [['grants', 'revoke'], 'bots: child-write-refused: grants is refused inside a bot run'],
      [['grants'], 'bots: child-write-refused: grants is refused inside a bot run'],
    ];
    for (const [args, line] of cases) {
      const refused = runCli(child, args);
      expect(refused.status, args.join(' ')).toBe(2);
      expect(firstLine(refused.stderr), args.join(' ')).toBe(line);
    }
    expect(filesUnder(world.stateRoot).sort()).toEqual(before);
    expect(stubRunCount(world)).toBe(0);
    expect(entries(queueOf(world).inbox)).toEqual([]);
    expect(existsSync(installFile(world.stateRoot, IDENTITY, 'manual-ok'))).toBe(false);
    expect(readSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'paused')).toEqual(pausedBefore);
    expect(readSwitch(world.stateRoot, IDENTITY, 'manual-ok', 'disabled')).toBeNull();
  }, 120_000);

  it('keeps the read forms open to a bot child', () => {
    // A child may still read: the transcript, the status table and the inbox answer as they do for the operator.
    const world = botWorld();
    const session = { ...world, env: { ...world.env, AI_SESSION_CHILD: '1' } };
    for (const args of [['chat', 'manual-ok', '--transcript'], ['status'], ['inbox']]) {
      const read = runCli(session, args);
      const operator = runCli(world, args);
      expect(read.stderr, args.join(' ')).not.toContain('child-write-refused');
      expect(read.status, args.join(' ')).toBe(operator.status);
    }
  }, 120_000);

  it('review recorded', () => {
    const world = botWorld();
    const created = new Date();
    const id = newRunId(created);
    const item: NeedsYouItem = {
      id,
      runId: id,
      botId: 'memory-proposals',
      identity: IDENTITY,
      question: 'Remember this fact for manual-ok: Prefers ISO dates.',
      options: ['confirm', 'reject'],
      createdAt: created.toISOString(),
      expiresAt: needsYouExpiry(created, 7),
      evidence: [],
      prompt: 'Read the sales sheet and report the quarter.',
      specFolder: null,
      answer: null,
      resumeRequestId: null,
      kind: 'memory-proposal',
      proposalType: 'user',
      proposalFact: 'Prefers ISO dates.',
      proposalBotId: 'manual-ok',
    };
    const written = writeNeedsYouItem(world.stateRoot, item);
    if (!written.ok) throw new Error(written.reason);

    const answered = runCli(world, ['answer', id, 'confirm']);
    expect(answered.status).toBe(0);
    expect(answered.stdout).toBe(`bots: item ${id} answered; memory-proposal review recorded\n`);
    // A review settles in place, so nothing waits in the inbox for a run to consume.
    expect(entries(queueOf(world).inbox)).toEqual([]);
  }, 60_000);

  it('grant-scope-unsupported', () => {
    const world = botWorld();
    const item = writeItem(world, 'manual-ok');

    const refused = runCli(world, ['answer', item.id, 'yes', '--scope', 'conversation']);
    expect(refused.status).toBe(2);
    expect(firstLine(refused.stderr)).toBe('bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always');
    expect(refused.stdout).toBe('');
  }, 60_000);
});

describe('bots answer --scope', () => {
  it('grant-scope-unsupported', () => {
    const world = botWorld();
    const born: NeedsYouGrant = { kind: 'post', action: 'Ship the release?', rung: 'kind', scope: null, grantedBy: null, grantedAt: null };
    const item = writeGrantedItem(world, 'manual-ok', 'Ship the release?', born);

    // A conversation-wide allow has no store, so it is refused and the item keeps its born grant.
    for (const scope of ['conversation']) {
      const refused = runCli(world, ['answer', item.id, 'yes', '--scope', scope]);
      expect(refused.status).toBe(2);
      expect(firstLine(refused.stderr)).toBe('bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always');
      const stored = readNeedsYouItem(world.stateRoot, IDENTITY, item.id);
      if (!stored.ok) throw new Error(stored.reason);
      expect(needsYouState(stored.value)).toBe('open');
      expect(stored.value.grants).toEqual(born);
    }

    const once = writeGrantedItem(world, 'manual-ok', 'Ship the release?', born);
    expect(runCli(world, ['answer', once.id, 'yes', '--scope', 'once']).status).toBe(0);
    const deny = writeGrantedItem(world, 'manual-ok', 'Ship the release?', born);
    expect(runCli(world, ['answer', deny.id, 'yes', '--scope', 'deny']).status).toBe(0);
  }, 60_000);
});

describe('bots schedule install', () => {
  it('refuses full access without a tty', () => {
    const world = botWorld();
    const refused = runCli(world, ['schedule', 'install', 'manual-ok', '--full-access']);
    expect(refused.status).toBe(2);
    expect(firstLine(refused.stderr)).toBe('bots: --full-access needs a tty');
    expect(existsSync(installFile(world.stateRoot, IDENTITY, 'manual-ok'))).toBe(false);
  }, 60_000);

  it('records full access for a non-cron bot', () => {
    const world = botWorld();
    addRunnerTree(world.checkoutRoot);
    const agentsDir = tempDir('bots-agents-');
    const seams = installerSeams(agentsDir);
    const input = { checkoutRoot: world.checkoutRoot, skilledTree: world.skilledTree, botId: 'manual-ok', env: world.env, seams };

    const granted = installSchedule({ ...input, fullAccess: true });
    if (!granted.ok) throw new Error(`${granted.reason}: ${granted.detail ?? ''}`);
    expect(granted.value.recordedOnly?.triggerKind).toBe('manual');
    expect(granted.value.record.fullAccess).toBe(true);
    expect(granted.value.record.labels).toEqual([]);
    const record = readInstallRecord(world.stateRoot, IDENTITY, 'manual-ok');
    expect(record?.fullAccess).toBe(true);
    expect(record?.labels).toEqual([]);
    expect(readdirSync(agentsDir)).toEqual([]);

    expect(installSchedule(input)).toMatchObject({ ok: false, reason: 'trigger-not-cron' });

    expect(runCli(world, ['schedule', 'install', 'manual-ok']).status).toBe(4);
  }, 120_000);
});

describe('the activity and inbox payloads', () => {
  it("match the screen's types", () => {
    const world = botWorld();
    writeInboxFixture(world);

    const all = runCli(world, ['inbox', '--json', '--all']);
    expect(all.status).toBe(0);
    const payload = JSON.parse(all.stdout) as { version: number; items: Record<string, unknown>[] };
    expect(payload).toEqual(shiftedPayload(INBOX_FIXTURE.expectAll));

    const keys = ['id', 'botId', 'kind', 'question', 'state', 'at', 'options', 'createdAt', 'expiresAt', 'answer', 'grants'];
    expect(payload.items).toHaveLength(3);
    for (const item of payload.items) expect(Object.keys(item)).toEqual(keys);
  }, 60_000);
});

// ───────────────────────────────────────────────────────────────────
// THE PAYLOAD TYPES THE SCREEN READS
// ───────────────────────────────────────────────────────────────────
//
// The screen draws three payloads from one contract and the CLI produces
// them. A key the contract names and the CLI stops printing is a blank
// column on the screen, so the tables below are read from the contract and
// checked against both the CLI's real output and the sample files the
// screen is built from. A key the CLI has never printed is left out, because
// no output here could check it.

const PAYLOAD_DIR = join(
  REAL_CHECKOUT,
  'specs',
  'system-skilled-bots',
  '003-openbot-parity-build',
  '003-terminal-screen',
  '002-architecture-and-contracts',
  'design',
  'payloads',
);

type JsonType = 'string' | 'boolean' | 'integer' | 'array' | 'object';

interface CheckedKey {
  path: string;
  type: JsonType;
  nullable: boolean;
}

/** One key of a payload, with the type the contract names and whether null is allowed. */
function checked(path: string, type: JsonType, nullable = false): CheckedKey {
  return { path, type, nullable };
}

/** `bots status --json`, the keys the report itself carries. */
const STATUS_KEYS: CheckedKey[] = [
  checked('version', 'integer'),
  checked('indexPath', 'string'),
  checked('builtAt', 'string', true),
  checked('updatedAt', 'string', true),
  checked('stale', 'boolean'),
  checked('staleIdentities', 'array'),
  checked('rows', 'array'),
  checked('duplicateRoots', 'array'),
  checked('notes', 'array'),
];

/** One `kind: 'bot'` row of `bots status --json`. */
const STATUS_BOT_KEYS: CheckedKey[] = [
  checked('kind', 'string'),
  checked('identity', 'string'),
  checked('botId', 'string'),
  checked('state', 'string'),
  checked('flags', 'array'),
  checked('path', 'string', true),
  checked('previousPath', 'string', true),
  checked('pathState', 'string', true),
  checked('installed', 'boolean'),
  checked('labels', 'array'),
  checked('launchd', 'array'),
  checked('reinstall', 'array'),
  checked('fix', 'string', true),
  checked('heldBy', 'string', true),
  checked('lastRun', 'object', true),
  checked('lastRun.runId', 'string'),
  checked('lastRun.dispatchedAt', 'string'),
  checked('lastRun.exitReason', 'string'),
  checked('lastRun.exitClass', 'string', true),
  checked('lastRun.needsYouItemId', 'string', true),
  checked('lastRun.delivery', 'array'),
];

/** One `kind: 'needs-you'` row of `bots status --json`. */
const STATUS_ITEM_KEYS: CheckedKey[] = [
  checked('kind', 'string'),
  checked('identity', 'string'),
  checked('itemId', 'string'),
  checked('botId', 'string'),
  checked('runId', 'string'),
  checked('state', 'string'),
  checked('createdAt', 'string'),
  checked('expiresAt', 'string'),
  checked('delivery', 'array'),
];

/** `bots activity --json`, the keys the payload itself carries. */
const ACTIVITY_KEYS: CheckedKey[] = [
  checked('version', 'integer'),
  checked('groups', 'array'),
];

/** One group of `bots activity --json`. */
const ACTIVITY_GROUP_KEYS: CheckedKey[] = [
  checked('id', 'string'),
  checked('title', 'string'),
  checked('rows', 'array'),
];

/** One row of one activity group. Every row carries the same keys. */
const ACTIVITY_ROW_KEYS: CheckedKey[] = [
  checked('botId', 'string'),
  checked('identity', 'string'),
  checked('state', 'string'),
  checked('at', 'string'),
  checked('actor', 'string', true),
  checked('runId', 'string', true),
  checked('schedule', 'string', true),
];

/** `bots inbox --json`, the keys the payload itself carries. */
const INBOX_KEYS: CheckedKey[] = [
  checked('version', 'integer'),
  checked('items', 'array'),
];

/** One item of `bots inbox --json`. */
const INBOX_ITEM_KEYS: CheckedKey[] = [
  checked('id', 'string'),
  checked('botId', 'string'),
  checked('kind', 'string', true),
  checked('question', 'string'),
  checked('state', 'string'),
  checked('at', 'string'),
  checked('options', 'array', true),
  checked('createdAt', 'string'),
  checked('expiresAt', 'string'),
  checked('answer', 'object', true),
];

/** The answer an item carries once it is answered. */
const ANSWER_KEYS: CheckedKey[] = [
  checked('text', 'string'),
  checked('answeredAt', 'string'),
  checked('by', 'string', true),
  checked('scope', 'string'),
];

/** A marker for a path that is not there, so a null value is never read as an absent one. */
const ABSENT = Symbol('absent');

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** The value at a dotted path, or ABSENT when a segment is not there. */
function valueAt(target: unknown, path: string): unknown {
  let node = target;
  for (const part of path.split('.')) {
    if (!isObject(node)) return ABSENT;
    if (!Object.hasOwn(node, part)) return ABSENT;
    node = node[part];
  }
  return node;
}

/** Whether a value is the JSON type the contract names. */
function hasType(value: unknown, type: JsonType): boolean {
  switch (type) {
    case 'string':
      return typeof value === 'string';
    case 'boolean':
      return typeof value === 'boolean';
    case 'integer':
      return typeof value === 'number' && Number.isInteger(value);
    case 'array':
      return Array.isArray(value);
    case 'object':
      return isObject(value);
  }
}

/**
 * Every checked key of one object that is missing or carries the wrong type.
 * A path under a null parent is not checked, because the parent's null is
 * what the contract allows there.
 */
function keyProblems(target: Record<string, unknown>, keys: CheckedKey[], where: string): string[] {
  const problems: string[] = [];
  for (const entry of keys) {
    const value = valueAt(target, entry.path);
    if (value === ABSENT) {
      const cut = entry.path.lastIndexOf('.');
      if (cut !== -1 && valueAt(target, entry.path.slice(0, cut)) === null) continue;
      problems.push(`${where}: ${entry.path} is missing`);
      continue;
    }
    if (value === null) {
      if (!entry.nullable) problems.push(`${where}: ${entry.path} is null`);
      continue;
    }
    if (!hasType(value, entry.type)) problems.push(`${where}: ${entry.path} is not ${entry.type}`);
  }
  return problems;
}

/** Every checked key of a status payload and of each row it holds. */
function statusProblems(payload: Record<string, unknown>, where: string): string[] {
  const problems = keyProblems(payload, STATUS_KEYS, where);
  const rows = payload.rows;
  if (!Array.isArray(rows)) return problems;
  for (const [at, row] of rows.entries()) {
    if (!isObject(row)) {
      problems.push(`${where} rows[${at}]: not an object`);
      continue;
    }
    if (row.kind === 'bot') problems.push(...keyProblems(row, STATUS_BOT_KEYS, `${where} rows[${at}]`));
    else if (row.kind === 'needs-you') problems.push(...keyProblems(row, STATUS_ITEM_KEYS, `${where} rows[${at}]`));
    else problems.push(`${where} rows[${at}]: kind ${String(row.kind)} is neither bot nor needs-you`);
  }
  return problems;
}

/** Every checked key of an activity payload, of each group and of each row. */
function activityProblems(payload: Record<string, unknown>, where: string): string[] {
  const problems = keyProblems(payload, ACTIVITY_KEYS, where);
  const groups = payload.groups;
  if (!Array.isArray(groups)) return problems;
  for (const [at, group] of groups.entries()) {
    if (!isObject(group)) {
      problems.push(`${where} groups[${at}]: not an object`);
      continue;
    }
    problems.push(...keyProblems(group, ACTIVITY_GROUP_KEYS, `${where} groups[${at}]`));
    const rows = group.rows;
    if (!Array.isArray(rows)) continue;
    for (const [index, row] of rows.entries()) {
      if (!isObject(row)) {
        problems.push(`${where} groups[${at}] rows[${index}]: not an object`);
        continue;
      }
      problems.push(...keyProblems(row, ACTIVITY_ROW_KEYS, `${where} groups[${at}] rows[${index}]`));
    }
  }
  return problems;
}

/** Every checked key of an inbox payload, of each item and of each answer it holds. */
function inboxProblems(payload: Record<string, unknown>, where: string): string[] {
  const problems = keyProblems(payload, INBOX_KEYS, where);
  const items = payload.items;
  if (!Array.isArray(items)) return problems;
  for (const [at, item] of items.entries()) {
    if (!isObject(item)) {
      problems.push(`${where} items[${at}]: not an object`);
      continue;
    }
    problems.push(...keyProblems(item, INBOX_ITEM_KEYS, `${where} items[${at}]`));
    if (isObject(item.answer)) problems.push(...keyProblems(item.answer, ANSWER_KEYS, `${where} items[${at}].answer`));
  }
  return problems;
}

/** Write one answered needs-you item, so the answer's own keys are checked too. */
function writeAnsweredItem(world: BotWorld, botId: string): NeedsYouItem {
  const created = new Date();
  const id = newRunId(created);
  const item: NeedsYouItem = {
    id,
    runId: id,
    botId,
    identity: IDENTITY,
    question: 'Which channel?',
    options: ['email', 'chat'],
    createdAt: created.toISOString(),
    expiresAt: needsYouExpiry(created, 7),
    evidence: [],
    prompt: 'The parked prompt.',
    specFolder: null,
    answer: { text: 'email', answeredAt: created.toISOString(), by: 'ada', scope: 'once' },
    resumeRequestId: null,
  };
  const written = writeNeedsYouItem(world.stateRoot, item);
  if (!written.ok) throw new Error(written.reason);
  return item;
}

describe('bots activity and inbox', () => {
  it('payload types', async () => {
    const world = botWorld();
    // An open item holds its bot, so the two items name bots this test never runs.
    writeItem(world, 'digest');
    writeAnsweredItem(world, 'archive');

    const completed = await runBot(world.input('manual-ok', { actor: 'ada' }));
    expect(completed.kind).toBe('completed');
    const refused = await runBot(world.input('failing-precheck', { actor: 'ada' }));
    expect(refused.kind).toBe('refused');

    const status = runCli(world, ['status', '--json']);
    expect(status.status).toBe(0);
    const statusPayload = JSON.parse(status.stdout) as Record<string, unknown>;

    const activity = runCli(world, ['activity', '--json']);
    expect(activity.status).toBe(0);
    const activityPayload = JSON.parse(activity.stdout) as Record<string, unknown>;

    const inbox = runCli(world, ['inbox', '--json', '--all']);
    expect(inbox.status).toBe(0);
    const inboxPayload = JSON.parse(inbox.stdout) as Record<string, unknown>;

    // Every table below is exercised, so none of them passes on an empty list.
    const statusRows = statusPayload.rows as Record<string, unknown>[];
    expect(statusRows.filter((row) => row.kind === 'bot').length).toBeGreaterThan(0);
    expect(statusRows.filter((row) => row.kind === 'needs-you').length).toBeGreaterThan(0);
    expect(statusRows.some((row) => row.kind === 'bot' && row.lastRun !== null)).toBe(true);
    const activityRows = (activityPayload.groups as Record<string, unknown>[]).flatMap((group) => group.rows as Record<string, unknown>[]);
    expect(activityRows.length).toBeGreaterThan(0);
    expect((inboxPayload.items as Record<string, unknown>[]).some((item) => item.answer !== null)).toBe(true);

    expect([
      ...statusProblems(statusPayload, 'status'),
      ...activityProblems(activityPayload, 'activity'),
      ...inboxProblems(inboxPayload, 'inbox'),
    ]).toEqual([]);

    // The same table against the samples the screen reads, so a key the
    // contract names and the sample never carries is caught here.
    const samples = {
      status: JSON.parse(readFileSync(join(PAYLOAD_DIR, 'status.json'), 'utf8')) as Record<string, unknown>,
      activity: JSON.parse(readFileSync(join(PAYLOAD_DIR, 'activity.json'), 'utf8')) as Record<string, unknown>,
      inbox: JSON.parse(readFileSync(join(PAYLOAD_DIR, 'inbox.json'), 'utf8')) as Record<string, unknown>,
    };
    expect([
      ...statusProblems(samples.status, 'status.json'),
      ...activityProblems(samples.activity, 'activity.json'),
      ...inboxProblems(samples.inbox, 'inbox.json'),
    ]).toEqual([]);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// REMEMBER AND THE MEMORY PROPOSAL REVIEW
// ───────────────────────────────────────────────────────────────────
//
// A fact is appended as one whole line and the file is bounded, so a caller
// past a bound reads a refusal rather than a rewritten file. A review item
// settles in place and queues no run, so the inbox stays empty.

describe('bots remember', () => {
  it('as', () => {
    const world = botWorld();
    const shared = sharedMemoryFile(world.stateRoot);
    const me = userInfo().username;

    const first = runCli(world, ['remember', 'the sales sheet is Q3']);
    expect(first.status).toBe(0);
    expect(first.stdout).toMatch(/^bots: entry 1 in .*shared\.md \(1 of 60 entries, \d+ of 3600 bytes\)\n$/);
    const one = readMemoryFile(shared);
    expect(one.entries).toHaveLength(1);
    expect(one.entries[0]).toMatchObject({ actor: me, type: 'general', source: 'bots remember' });

    // A name that is not the OS user needs a terminal, so a script cannot claim one.
    const foreign = me === 'ada' ? 'grace' : 'ada';
    const refused = runCli(world, ['remember', 'the second fact', '--as', foreign]);
    expect(refused.status).toBe(2);
    expect(firstLine(refused.stderr)).toBe('bots: --as needs a tty');
    expect(readMemoryFile(shared).entries).toHaveLength(1);

    if (process.platform === 'darwin') {
      // The pty is the child's, so script's own stdin is a file: a socket there makes script fail.
      const pty = spawnSync('script', ['-q', '/dev/null', process.execPath, BOTS_CLI, 'remember', 'the second fact', '--as', 'ada', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
        env: world.env,
        encoding: 'utf8',
        timeout: 60_000,
        stdio: ['ignore', 'pipe', 'pipe'],
      });
      expect(pty.status).toBe(0);
      const two = readMemoryFile(shared);
      expect(two.entries).toHaveLength(2);
      expect(two.entries[1].actor).toBe('ada');
    }

    // A name that is the OS user needs no terminal, so a script may claim its own name.
    const third = runCli(world, ['remember', 'a third fact', '--as', me]);
    expect(third.status).toBe(0);
    const withThird = readMemoryFile(shared).entries;
    expect(withThird[withThird.length - 1].actor).toBe(me);

    const listed = runCli(world, ['remember', '--list', '--json']);
    expect(listed.status).toBe(0);
    const document = JSON.parse(listed.stdout) as { version: number; botId: string | null; entryCount: number };
    expect(document.version).toBe(1);
    expect(document.botId).toBeNull();
    expect(document.entryCount).toBe(readMemoryFile(shared).entries.length);
  }, 120_000);

  it('remember too long', () => {
    const world = botWorld();
    const shared = sharedMemoryFile(world.stateRoot);

    // The length check runs before any file is read, so a refused fact leaves no file behind.
    const tooLong = runCli(world, ['remember', 'x'.repeat(401)]);
    expect(tooLong.status).toBe(2);
    expect(firstLine(tooLong.stderr)).toBe('bots: memory-entry-too-long: 401');
    expect(existsSync(shared)).toBe(false);

    const atBound = runCli(world, ['remember', 'x'.repeat(400)]);
    expect(atBound.status).toBe(0);

    const both = runCli(world, ['remember', '--list', '--forget', '0000beef']);
    expect(both.status).toBe(2);
    expect(firstLine(both.stderr)).toBe('bots: remember takes --list or --forget, not both');

    // The list reads every entry, so a filter it would ignore is refused rather than dropped.
    const typed = runCli(world, ['remember', '--list', '--type', 'user']);
    expect(typed.status).toBe(2);
    expect(firstLine(typed.stderr)).toBe('bots: remember --list takes no --type');

    const named = runCli(world, ['remember', '--list', '--as', 'ada']);
    expect(named.status).toBe(2);
    expect(firstLine(named.stderr)).toBe('bots: remember --list takes no --as');

    const shortId = runCli(world, ['remember', '--forget', '1']);
    expect(shortId.status).toBe(2);
    expect(firstLine(shortId.stderr)).toBe('bots: --forget takes an entry id');

    const noFact = runCli(world, ['remember']);
    expect(noFact.status).toBe(2);
    expect(firstLine(noFact.stderr)).toBe('bots: remember needs a fact');
  }, 60_000);

  it('remember bot id', () => {
    const world = botWorld();
    const shared = sharedMemoryFile(world.stateRoot);

    const unsafe = runCli(world, ['remember', 'x', '--bot', '../etc']);
    expect(unsafe.status).toBe(2);
    expect(firstLine(unsafe.stderr)).toBe('bots: bot-id-invalid: ../etc');

    // A bot's own file sits inside its identity folder, so the shared file stays absent.
    const own = runCli(world, ['remember', 'Prefers ISO dates.', '--bot', 'manual-ok']);
    expect(own.status).toBe(0);
    const file = botMemoryFile(world.stateRoot, IDENTITY, 'manual-ok');
    if (!file.ok) throw new Error(file.reason);
    const mine = readMemoryFile(file.value).entries;
    expect(mine).toHaveLength(1);
    expect(mine[0]).toMatchObject({ text: 'Prefers ISO dates.', type: 'general', source: 'bots remember' });
    expect(existsSync(shared)).toBe(false);

    const unknown = runCli(world, ['remember', '--forget', '0000beef', '--bot', 'manual-ok']);
    expect(unknown.status).toBe(2);
    expect(firstLine(unknown.stderr)).toBe('bots: memory-entry-unknown: 0000beef');

    // A bot run's child may read memory and may not write it, so the marker refuses the write form.
    const childEnv = { ...world.env, AI_SESSION_CHILD: '1' };
    const childWrite = spawnSync(process.execPath, [BOTS_CLI, 'remember', 'x', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      env: childEnv,
      encoding: 'utf8',
      timeout: 60_000,
    });
    expect(childWrite.status).toBe(2);
    expect(firstLine(childWrite.stderr)).toBe('bots: child-write-refused: remember runs no write inside a bot run');

    const childList = spawnSync(process.execPath, [BOTS_CLI, 'remember', '--list', '--repo', world.checkoutRoot, '--skilled-tree', world.skilledTree], {
      env: childEnv,
      encoding: 'utf8',
      timeout: 60_000,
    });
    expect(childList.status).toBe(0);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// THE SKILL PROPOSAL VERB
// ───────────────────────────────────────────────────────────────────
//
// A finished run becomes a draft skill and one review item, and the verb
// refuses before it writes anything, so a missing record leaves no folder
// behind and a bad name never reaches the runtime.

/** A record with every field group filled, for one completed run of a bot. */
function completedRecord(runFolder: string, runId: string): RunRecord {
  return {
    schemaVersion: 1,
    identity: {
      repository: IDENTITY,
      repositoryPath: '/work/acme/tool',
      botId: 'manual-ok',
      runId,
      definitionDigest: 'sha256:abc123',
    },
    request: { requestId: 'req-1', leaseNonce: 'nonce-1', resultEventId: 'evt-1', firedSlot: '2026-11-23T09:00:00Z' },
    dispatch: {
      source: 'launchd',
      scheduledAt: '2026-11-23T09:00:00Z',
      dispatchedAt: '2026-11-23T09:00:04Z',
      latenessSeconds: 4,
      latenessClass: 'on-time',
      skippedSlots: { count: 0, slots: [] },
    },
    budget: {
      declared: { maxIterations: 6, maxDurationMinutes: 120, timeoutSeconds: 900 },
      measured: { iterations: 3, elapsedMinutes: 12.5, costUsd: null, costSource: null },
    },
    posture: { isolation: 'worktree', sandbox: 'workspace-write', executorKind: 'cli-opencode', model: 'deepseek-v4-flash', apps: [] },
    exit: { reason: 'completed', class: null, needsYouItemId: null },
    evidence: {
      runFolder,
      ledgerDir: `${runFolder}/ledger`,
      receiptDir: `${runFolder}/receipts`,
      observabilityStream: `${runFolder}/events.jsonl`,
      worktreePath: '/work/acme/tool-wt/r1',
      branch: 'bots/r1',
    },
    delivery: [{ channel: 'desktop', target: 'local', state: 'attempted', evidence: null }],
  };
}

describe('bots skill propose', () => {
  it('writes both files and the item', () => {
    const world = botWorld();
    const runId = newRunId();
    const written = writeRunRecord(world.stateRoot, completedRecord(tempDir('bots-run-'), runId));
    if (!written.ok) throw new Error(written.reason);

    const proposed = runCli(world, ['skill', 'propose', runId, '--name', 'report']);
    expect(proposed.status).toBe(0);
    expect(proposed.stdout).toBe(`bots: proposal for skill report written at proposals/${runId}\n`);
    expect(proposed.stderr).toBe('');
    expect(existsSync(proposalFile(world.stateRoot, IDENTITY, runId, 'draft'))).toBe(true);
    expect(existsSync(proposalFile(world.stateRoot, IDENTITY, runId, 'proposal'))).toBe(true);

    const inbox = runCli(world, ['inbox']);
    expect(inbox.status).toBe(0);
    const lines = inbox.stdout.split('\n');
    const row = lines.find((line) => line.startsWith('open')) ?? '';
    expect(row).toContain(runId);
    expect(row).toContain('skill-proposals');
    expect(lines).toContain('\tPropose skill report?');

    const json = runCli(world, ['inbox', '--json']);
    expect(json.status).toBe(0);
    const payload = JSON.parse(json.stdout) as { version: number; items: Record<string, unknown>[] };
    const item = payload.items.find((entry) => entry.id === runId);
    expect(item).toMatchObject({ botId: 'skill-proposals', kind: 'skill-proposal' });
    expect(item?.grants).toMatchObject({ kind: 'other', rung: 'bot', scope: null });
  }, 60_000);

  it('refuses a missing run record', () => {
    const world = botWorld();
    const refused = runCli(world, ['skill', 'propose', 'run-1']);
    expect(refused.status).toBe(4);
    expect(refused.stdout).toBe('');
    expect(firstLine(refused.stderr)).toBe('bots: run-record-missing: run-1');
    expect(existsSync(identityStatePaths(world.stateRoot, IDENTITY).proposals)).toBe(false);
  }, 60_000);

  it('refuses a bad name as usage', () => {
    const world = botWorld();
    const badName = runCli(world, ['skill', 'propose', 'run-1', '--name', 'Bad_Name']);
    expect(badName.status).toBe(2);
    expect(firstLine(badName.stderr)).toBe('bots: --name takes a skill name');

    const badAction = runCli(world, ['skill', 'frob', 'run-1']);
    expect(badAction.status).toBe(2);
    expect(firstLine(badAction.stderr)).toBe('bots: unknown action: frob');
  }, 60_000);
});

describe('IO-04 named checker refusal in the CLI', () => {
  it('prints the one invariant that failed this bot', () => {
    const world = botWorld();
    addRunnerTree(world.checkoutRoot);
    // The job environment the installer compares resolves this state root only when the config names it.
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), JSON.stringify({ identity: IDENTITY, stateRoot: world.stateRoot }));
    // One server name in the checkout, so the bot's own name is the only unknown one.
    writeFileSync(join(world.checkoutRoot, '.utcp_config.json'), JSON.stringify({ version: '1.0', manual_call_templates: [{ name: 'notes', call_template_type: 'cli' }] }));
    writeBot(world, 'apps-typo', [
      '---',
      'id: apps-typo',
      'trigger: {kind: cron, expression: "0 2 * * *"}',
      'runtime: {kind: cli-codex}',
      'isolation: worktree',
      'delivery: local-only',
      'apps: [notse]',
      '---',
      'Use the servers.',
      '',
    ].join('\n'));

    const refused = runCli(world, ['schedule', 'install', 'apps-typo']);
    expect(refused.status).toBe(4);
    expect(firstLine(refused.stderr)).toMatch(/^bots: apps-unknown-server/);
  }, 120_000);

  it('keeps checker-failed when two invariants fail this bot', () => {
    const world = botWorld();
    addRunnerTree(world.checkoutRoot);
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), JSON.stringify({ identity: IDENTITY, stateRoot: world.stateRoot }));
    writeFileSync(join(world.checkoutRoot, '.utcp_config.json'), JSON.stringify({ version: '1.0', manual_call_templates: [{ name: 'notes', call_template_type: 'cli' }] }));
    // An unknown runtime kind is a second invariant on this bot, so the refusal keeps the joined reason.
    writeBot(world, 'apps-typo', [
      '---',
      'id: apps-typo',
      'trigger: {kind: cron, expression: "0 2 * * *"}',
      'runtime: {kind: cli-nope}',
      'isolation: worktree',
      'delivery: local-only',
      'apps: [notse]',
      '---',
      'Use the servers.',
      '',
    ].join('\n'));

    const refused = runCli(world, ['schedule', 'install', 'apps-typo']);
    expect(refused.status).toBe(4);
    expect(firstLine(refused.stderr)).toMatch(/^bots: checker-failed/);
  }, 120_000);
});

describe('IO-17 failed read is not an empty list', () => {
  it('marks the row of a damaged state file unknown', () => {
    const world = botWorld();
    writeBot(world, 'digest', ['---', 'id: digest', 'routine:', '  what: the morning digest', '  starts:', '    - {kind: cron, expression: "15 */6 * * *"}', '  does: tell', '  until: the digest is sent', 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Summarize the commits.', ''].join('\n'));

    const damaged = routineStateFile(world.stateRoot, IDENTITY, 'digest');
    mkdirSync(dirname(damaged), { recursive: true });
    writeFileSync(damaged, '{bad');

    const run = runCli(world, ['routines']);
    expect(run.status).toBe(0);
    expect(run.stderr).toContain('bots: read failed: routine state digest');
    expect(run.stdout).not.toContain('bots: no routines');
    const digestLine = run.stdout.split('\n').find((line) => line.startsWith('digest\t'));
    if (digestLine === undefined) throw new Error('the digest row did not print');
    expect(digestLine.split('\t')[5]).toBe('unknown');
  }, 60_000);

  it('prints no empty line when a definition does not read', () => {
    const world = botWorld();
    // A routine block with only what: set fails the reader, so no row is built from it.
    writeBot(world, 'broken', ['---', 'id: broken', 'routine:', '  what: the broken routine', '---', 'The body.', ''].join('\n'));

    const run = runCli(world, ['routines']);
    expect(run.status).toBe(0);
    expect(run.stderr).toContain('bots: read failed: broken BOT.md: ');
    expect(run.stdout).not.toContain('bots: no routines');
  }, 60_000);

  it('prints no empty inbox line when an item does not read', () => {
    const world = botWorld();
    const folder = identityStatePaths(world.stateRoot, IDENTITY).needsYou;
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, 'damaged-item.json'), '{bad');

    const run = runCli(world, ['inbox']);
    expect(run.status).toBe(0);
    expect(run.stderr).toContain('bots: read failed: item ');
    expect(run.stdout).not.toContain('bots: no open or expired needs-you items');
  }, 60_000);

  it('prints the failed-read line when the needs-you folder cannot be listed', () => {
    const world = botWorld();
    const folder = identityStatePaths(world.stateRoot, IDENTITY).needsYou;
    // A plain file where the folder belongs makes the listing fail, so the inbox is not empty.
    mkdirSync(dirname(folder), { recursive: true });
    writeFileSync(folder, 'not a folder');

    const run = runCli(world, ['inbox']);
    expect(run.status).toBe(1);
    expect(run.stderr).toContain('bots: read failed: the needs-you folder (');
    expect(run.stderr).toContain('open items may be hidden');
    expect(run.stdout).not.toContain('bots: no open or expired needs-you items');
  }, 60_000);
});

describe('IO-09 empty states teach', () => {
  it('prints the routines teaching line under the empty line', () => {
    const world = botWorld();

    const run = runCli(world, ['routines']);
    expect(run.status).toBe(0);
    const lines = run.stdout.split('\n');
    const empty = lines.indexOf('bots: no routines');
    expect(empty).toBeGreaterThanOrEqual(0);
    expect(lines[empty + 1]).toBe('A routine is the four-part block in a BOT.md: what it does, when it starts, whether it acts or tells, and when it is done.');

    // The machine read stays a bare list, so a caller parsing it never meets the teaching copy.
    const json = runCli(world, ['routines', '--json']);
    expect(json.status).toBe(0);
    const payload = JSON.parse(json.stdout) as { routines: unknown[] };
    expect(payload.routines).toEqual([]);
    expect(json.stdout).not.toContain('A routine is the four-part block');
  }, 60_000);

  it('prints the inbox teaching line under the empty line', () => {
    const world = botWorld();

    const run = runCli(world, ['inbox']);
    expect(run.status).toBe(0);
    const lines = run.stdout.split('\n');
    const empty = lines.indexOf('bots: no open or expired needs-you items');
    expect(empty).toBeGreaterThanOrEqual(0);
    expect(lines[empty + 1]).toBe('A bot that needs an answer appears here.');
  }, 60_000);

  it('prints the status teaching line under the empty line', () => {
    const world = botWorld();

    const run = runCli(world, ['status']);
    expect(run.status).toBe(0);
    const lines = run.stdout.split('\n');
    const empty = lines.indexOf('no bots and no open needs-you items');
    expect(empty).toBeGreaterThanOrEqual(0);
    expect(lines[empty + 1]).toBe('A bot appears here once it has run or its schedule is installed.');
  }, 60_000);
});

describe('PF-08 an empty plain drain', () => {
  it('exits 0 with nothing to say and leaves the queue folders made', () => {
    const world = botWorld();

    const run = runCli(world, ['drain']);
    expect(run.status).toBe(0);
    expect(run.stdout).toBe('');
    expect(run.stderr).toBe('');
    expect(existsSync(queueOf(world).inbox)).toBe(true);
    expect(existsSync(queueOf(world).claimed)).toBe(true);
  }, 60_000);

  it('still prints the line of a queued request', () => {
    const world = botWorld();
    approveBots(world);
    const sent = runCli(world, ['enqueue', 'manual-ok', '--source', 'manual', '--event-id', '1']);
    expect(sent.status).toBe(0);
    const requestId = /rq-[0-9a-f]{32}/.exec(sent.stdout)?.[0] as string;

    const run = runCli(world, ['drain']);
    expect(run.status).toBe(0);
    expect(run.stdout).toBe(`${requestId} ran\n`);
  }, 120_000);

  it('drains a queued request with a back-off stamp in the future', () => {
    const world = botWorld();
    approveBots(world);
    const sent = runCli(world, ['enqueue', 'manual-ok', '--source', 'manual', '--event-id', '2']);
    expect(sent.status).toBe(0);
    const requestId = /rq-[0-9a-f]{32}/.exec(sent.stdout)?.[0] as string;
    writeStateFile(drainBackoffFile(world.stateRoot, IDENTITY), { failures: 1, until: new Date(Date.now() + 3_600_000).toISOString(), reason: 'x' });

    const run = runCli(world, ['drain']);
    expect(run.status).toBe(0);
    expect(run.stdout).toBe(`${requestId} ran\n`);
  }, 120_000);
});

// ───────────────────────────────────────────────────────────────────
// ONE CALL ANSWERS SEVERAL READS
// ───────────────────────────────────────────────────────────────────
//
// The screen draws its panes from one spawn rather than one per pane, so the
// refresh form answers the inbox and each named read in one process. Every
// part is the bytes its own verb prints, so a pane reads the same either way.

describe('PF-06 one call answers several reads', () => {
  it('answers the inbox and each named read from one process', async () => {
    const world = botWorld();
    writeItem(world, 'digest');
    const completed = await runBot(world.input('manual-ok', { actor: 'ada' }));
    expect(completed.kind).toBe('completed');

    const refresh = runCli(world, ['inbox', '--json', '--with', 'status,activity,routines']);
    expect(refresh.status).toBe(0);
    const payload = JSON.parse(refresh.stdout) as { version: number; parts: Record<string, { code: number; stdout: string; stderr: string }> };
    expect(payload.version).toBe(1);
    expect(Object.keys(payload.parts)).toEqual(['inbox', 'status', 'activity', 'routines']);
    for (const name of ['inbox', 'status', 'activity', 'routines']) {
      const own = runCli(world, [name, '--json']);
      expect(own.status, name).toBe(0);
      expect(payload.parts[name], name).toEqual({ code: own.status, stdout: own.stdout, stderr: own.stderr });
    }
  }, 120_000);

  it('refuses a --with it cannot answer', () => {
    const world = botWorld();
    const cases: Array<[string[], string]> = [
      [['inbox', '--with', 'status'], 'bots: --with needs --json'],
      [['inbox', '--json', '--all', '--with', 'status'], 'bots: --with takes no --all'],
      [['inbox', '--json', '--with', ''], 'bots: --with needs at least one name'],
      [['inbox', '--json', '--with', 'status,'], 'bots: --with needs at least one name'],
      [['inbox', '--json', '--with', 'status,runs'], 'bots: --with names status, activity or routines: runs'],
      [['inbox', '--json', '--with', 'status,status'], 'bots: --with names each part once: status'],
    ];
    for (const [args, line] of cases) {
      const refused = runCli(world, args);
      expect(refused.status, args.join(' ')).toBe(2);
      expect(firstLine(refused.stderr), args.join(' ')).toBe(line);
    }
  }, 60_000);

  it('stays open inside a bot run', () => {
    const world = botWorld();
    const child = { ...world, env: { ...world.env, SKILLED_BOT_RUN_ID: 'r1' } };

    const run = runCli(child, ['inbox', '--json', '--with', 'status']);
    expect(run.status).toBe(0);
    expect(run.stderr).not.toContain('child-write-refused');
    const payload = JSON.parse(run.stdout) as { version: number; parts: Record<string, { code: number }> };
    expect(Object.keys(payload.parts)).toEqual(['inbox', 'status']);
    expect(payload.parts.inbox.code).toBe(0);
    expect(payload.parts.status.code).toBe(0);
  }, 60_000);
});
