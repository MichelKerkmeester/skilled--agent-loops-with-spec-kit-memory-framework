// ───────────────────────────────────────────────────────────────────
// MODULE: Command Asset Tests
// ───────────────────────────────────────────────────────────────────
//
// The /bots:* routes copy the CLI grammar and its outcomes by hand, so a
// route and the CLI drift apart with every check still green. This file reads
// the command text out of each workflow asset and holds it to the CLI in both
// directions: every command a route names must parse, and every option of a
// verb a route owns must be named by a step or carry a waiver with its reason.
//
// A waiver is a recorded decision, not a gap. It fails here once a step
// declares the option, so the list cannot outlive the missing step it excuses.

import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';

import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

/** The parsed form the CLI returns: one problem, help, or the parsed call. */
type ParseResult =
  | { error: string }
  | { help: true }
  | { verb: string; id: string | undefined; args: string[]; options: Record<string, string | true> };

/** The verb table: how many positional ids each verb takes and which options it accepts. */
type VerbSpecs = Record<string, { ids: number; options: string[] }>;

/** One waived option, with the reason the route does not pass it. */
interface Waiver {
  verb: string;
  option: string;
  reason: string;
}

const ROOT = resolve(import.meta.dirname, '..', '..', '..', '..', '..');
const ASSETS = join(ROOT, '.skilled', 'commands', 'bots', 'assets');
const CLI = join(ROOT, '.skilled', 'bin', 'bots.cjs');

const { parseArgs, VERB_SPECS } = createRequire(import.meta.url)(CLI) as {
  parseArgs: (argv: string[]) => ParseResult;
  VERB_SPECS: VerbSpecs;
};

/** The command prefix every route spells out before a CLI call. */
const PREFIX = 'node .skilled/bin/bots.cjs';

/** The options every verb takes, so they say nothing about a route's own coverage. */
const COMMON_OPTIONS = ['repo', 'skilled-tree'];

const RUN = ['bots-run-auto.yaml', 'bots-run-confirm.yaml'];
const CREATE = ['bots-create-auto.yaml', 'bots-create-confirm.yaml'];
const SCHEDULE = ['bots-schedule-auto.yaml', 'bots-schedule-confirm.yaml'];
const STATUS = ['bots-status-auto.yaml', 'bots-status-confirm.yaml'];
const WORKFLOWS = [...RUN, ...CREATE, ...SCHEDULE, ...STATUS];

/** The asset files each owned verb belongs to, which is where its steps are read. */
const OWNERS: Record<string, readonly string[]> = {
  run: RUN,
  stop: RUN,
  enqueue: RUN,
  drain: RUN,
  answer: RUN,
  chat: RUN,
  channel: RUN,
  remember: RUN,
  skill: RUN,
  grants: RUN,
  workflow: RUN,
  schedule: SCHEDULE,
  enable: SCHEDULE,
  disable: SCHEDULE,
  pause: SCHEDULE,
  resume: SCHEDULE,
  status: STATUS,
  inbox: STATUS,
  activity: STATUS,
  routines: STATUS,
};

/** The verbs no route runs: the CLI or the screen owns them, so no asset may claim one. */
const CLI_ONLY = ['secret', 'runs', 'setup', 'ui', 'intake'];

/**
 * The options a route leaves to its operator, each with the reason.
 *
 * A pass-through route names its subverb and hands the rest of the argv to the
 * CLI unchanged, so its step cannot spell out one flag per form.
 */
const WAIVERS: Waiver[] = [
  { verb: 'run', option: 'schedule-index', reason: 'only the installed schedule passes it, so a hand-typed route never does' },
  { verb: 'answer', option: 'as', reason: 'the answer records the OS user as the person who answered' },
  { verb: 'chat', option: 'conversation', reason: 'the route sends or reads one conversation, which the bot id names' },
  { verb: 'chat', option: 'json', reason: 'the route renders the text the operator reads, not the json document' },
  { verb: 'remember', option: 'bot', reason: 'the route writes the shared memory file, not one bot own file' },
  { verb: 'remember', option: 'type', reason: 'the route records a general fact and leaves the other types to the CLI' },
  { verb: 'remember', option: 'as', reason: 'the route records the OS user as the fact author' },
  { verb: 'remember', option: 'json', reason: 'the route prints the line the CLI prints, which is text' },
  { verb: 'enqueue', option: 'event-id', reason: 'the route always dedupes on --key, which it derives from the event id when one is given' },
  { verb: 'enqueue', option: 'prompt', reason: 'the prompt belongs to the event that queued the request, not to a hand-typed one' },
  { verb: 'enqueue', option: 'origin', reason: 'the route records the operator as the origin' },
  { verb: 'enqueue', option: 'fired-slot', reason: 'only the scheduler fires a slot' },
  { verb: 'enqueue', option: 'git-commit', reason: 'the hook producer writes the git-commit fan-out, never a hand-typed route' },
  { verb: 'drain', option: 'scheduled', reason: 'only the installed drain job passes it' },
  { verb: 'channel', option: 'role', reason: 'the route passes the roster subverb through and leaves the role to the CLI' },
  { verb: 'channel', option: 'secret', reason: 'a secret name is the operator own choice, so the route does not guess one' },
  { verb: 'channel', option: 'as', reason: 'the route records the OS user' },
  { verb: 'channel', option: 'json', reason: 'the route renders the text the operator reads' },
  { verb: 'channel', option: 'check', reason: 'setup is the guided flow a terminal runs, so the route points at it instead' },
  { verb: 'channel', option: 'remove', reason: 'setup is the guided flow a terminal runs, so the route points at it instead' },
  { verb: 'channel', option: 'tunnel', reason: 'the tunnel choice belongs to WhatsApp setup, which a terminal runs' },
  { verb: 'channel', option: 'hostname', reason: 'the hostname belongs to WhatsApp setup, which a terminal runs' },
  { verb: 'grants', option: 'json', reason: 'the route prints one line per grant, which is the text form' },
  { verb: 'workflow', option: 'json', reason: 'the route reads the id from bots workflow check, so it prints no document' },
  { verb: 'skill', option: 'name', reason: 'the draft takes the run bot id as its name unless the operator names one' },
  { verb: 'status', option: 'rebuild', reason: 'the route names this rewrite as the operator next step and never runs it' },
  { verb: 'status', option: 'json', reason: 'the route quotes the rows as printed' },
  { verb: 'status', option: 'all', reason: 'the route reads the checkout own identity' },
  { verb: 'status', option: 'unregister', reason: 'the route names an unregister as an operator step and never runs it' },
  { verb: 'inbox', option: 'json', reason: 'the route quotes the items as printed' },
  { verb: 'inbox', option: 'all', reason: 'the route reads the checkout own identity' },
  { verb: 'inbox', option: 'with', reason: 'the screen sends a combined refresh, which no route drives' },
];

/** The value a placeholder stands for, so a command parses on its grammar alone. */
const PLACEHOLDERS: Record<string, string> = {
  bot_id: 'example-bot',
  item_id: 'item-1',
  answer_text: 'approved',
  source: 'example',
  key: 'example-1',
  message: 'hello',
  channel_args: 'list',
  fact: 'a fact',
  run_id: 'run-1',
  as: 'operator',
  repo: '/consumer-checkout',
  scope: 'once',
  expires: '4',
  grant_id: 'example-bot.gate',
  workflow_id: 'release-review',
  port: '47800',
  team: '12345',
  'bot-id': 'example-bot',
  text: 'hello',
  title: 'notes',
  days: '7',
  'entry-id': 'a1b2c3d4',
};

/** The word a clause hands back to prose at, so only the command is kept. */
const CLAUSE_ENDS = [', ', ' or ', ' and ', '. '];

/** One token of a command: a quoted word, a placeholder or a bare word. */
const TOKEN = /"[^"]*"|'[^']*'|\{[^}]*\}|<[^>]*>|[^\s]+/g;

/** The string steps of one workflow asset. A checkpoint is a mapping, so it carries no command. */
function stepTexts(asset: string): string[] {
  const doc = parse(asset) as { execution?: { steps?: unknown[] } } | null;
  return (doc?.execution?.steps ?? []).filter((step): step is string => typeof step === 'string');
}

/** How many CLI calls an asset spells out, which is also how many must be extracted. */
function prefixCount(asset: string): number {
  return stepTexts(asset).reduce((total, step) => total + step.split(PREFIX).length - 1, 0);
}

/** The command text of one clause: everything before the prose that follows it. */
function commandText(raw: string): string {
  let text = raw;
  for (const marker of CLAUSE_ENDS) {
    const at = text.indexOf(marker);
    if (at !== -1) text = text.slice(0, at);
  }
  return text.replace(/[[\]]/g, '').replace(/[.,]+$/, '').trim();
}

/** The argv words of a command, with the quotes, the brackets and the punctuation dropped. */
function words(command: string): string[] {
  return (command.match(TOKEN) ?? [])
    .map((token) => token.replace(/^[["']+/, ''))
    .map((token) => token.replace(/[.,;]+$/, ''))
    .map((token) => token.replace(/["'\]]+$/, ''))
    .filter((token) => token !== '');
}

/** The fixed value a placeholder stands for. Anything else is passed through. */
function valueOf(token: string): string {
  const named = (token.startsWith('{') && token.endsWith('}')) || (token.startsWith('<') && token.endsWith('>'));
  if (!named) return token;
  return PLACEHOLDERS[token.slice(1, -1)] ?? 'value';
}

/** Every CLI call an asset names, with the step it came from. */
function commands(asset: string): Array<{ argv: string[]; step: string }> {
  const found: Array<{ argv: string[]; step: string }> = [];
  for (const step of stepTexts(asset)) {
    for (const clause of step.split(PREFIX).slice(1)) {
      found.push({ argv: words(commandText(clause)).map(valueOf), step });
    }
  }
  return found;
}

/**
 * The two refusals a generic bot id causes, whose value the schedule step leaves
 * to the operator. Every other refusal is a grammar drift the route must fix.
 */
const VALUE_ONLY = ['intake-port-invalid', 'intake-poll-team-invalid'];

/** The forward check: every command a route names parses against the CLI. */
function forwardProblems(assets: Map<string, string>): string[] {
  const problems: string[] = [];
  for (const [name, asset] of assets) {
    const expected = prefixCount(asset);
    const extracted = commands(asset);
    if (extracted.length !== expected) problems.push(`${name}: extracted ${extracted.length} commands from ${expected} call prefixes`);
    for (const { argv } of extracted) {
      if (argv.length === 0) {
        problems.push(`${name}: a call prefix carries no command`);
        continue;
      }
      const parsed = parseArgs(argv);
      if ('error' in parsed && !VALUE_ONLY.some((prefix) => parsed.error.startsWith(prefix))) {
        problems.push(`${name}: ${argv.join(' ')} -> ${parsed.error}`);
      }
    }
  }
  return problems;
}

/** The reverse check: every option of an owned verb is declared by a step or waived. */
function reverseProblems(assets: Map<string, string>, specs: VerbSpecs, waivers: Waiver[]): string[] {
  const problems: string[] = [];
  for (const waiver of waivers) {
    if (!specs[waiver.verb]) problems.push(`${waiver.verb} --${waiver.option}: waived but the CLI has no such verb`);
    else if (!specs[waiver.verb].options.includes(waiver.option)) problems.push(`${waiver.verb} --${waiver.option}: waived but the verb takes no such option`);
    if (waiver.reason.trim() === '') problems.push(`${waiver.verb} --${waiver.option}: the waiver carries no reason`);
  }
  for (const [verb, files] of Object.entries(OWNERS)) {
    if (!specs[verb]) continue;
    const declared = new Set<string>();
    for (const file of files) {
      for (const { argv, step } of commands(assets.get(file) ?? '')) {
        if (argv[0] !== verb) continue;
        for (const token of words(step)) if (token.startsWith('--')) declared.add(token.slice(2));
      }
    }
    const waived = new Map(waivers.filter((waiver) => waiver.verb === verb).map((waiver) => [waiver.option, waiver.reason]));
    for (const option of specs[verb].options) {
      if (COMMON_OPTIONS.includes(option)) continue;
      if (declared.has(option)) {
        if (waived.has(option)) problems.push(`${verb} --${option}: waived but a step already declares it, so the waiver is stale`);
        continue;
      }
      if (!waived.has(option)) problems.push(`${verb} --${option}: no step declares it and no waiver covers it`);
    }
  }
  return problems;
}

/** The owner check: every CLI verb is owned by a route or recorded as CLI or screen only. */
function ownerProblems(specs: VerbSpecs, owners: Record<string, readonly string[]>, cliOnly: string[]): string[] {
  const problems: string[] = [];
  for (const [verb, files] of Object.entries(owners)) {
    if (!specs[verb]) problems.push(`${verb}: an owner names a verb the CLI does not have`);
    if (cliOnly.includes(verb)) problems.push(`${verb}: both owned by a route and recorded as CLI or screen only`);
    for (const file of files) if (!WORKFLOWS.includes(file)) problems.push(`${verb}: owner names ${file}, which is not a workflow asset`);
  }
  for (const verb of Object.keys(specs)) {
    if (verb in owners || cliOnly.includes(verb)) continue;
    problems.push(`${verb}: neither owned by a route nor recorded as CLI or screen only`);
  }
  return problems;
}

/** Every check, over the assets a case hands in. */
function problemsFor(assets: Map<string, string>, specs: VerbSpecs = VERB_SPECS, waivers: Waiver[] = WAIVERS): string[] {
  return [...ownerProblems(specs, OWNERS, CLI_ONLY), ...forwardProblems(assets), ...reverseProblems(assets, specs, waivers)];
}

const REAL = new Map(WORKFLOWS.map((name) => [name, readFileSync(join(ASSETS, name), 'utf8')]));

describe('command assets', () => {
  it('runs every command a route names through the CLI', () => {
    expect(forwardProblems(REAL)).toEqual([]);
  });

  it('extracts one command for every call prefix in every asset', () => {
    const gaps = [...REAL].filter(([, asset]) => commands(asset).length !== prefixCount(asset)).map(([name]) => name);
    expect(gaps).toEqual([]);
    expect(prefixCount(REAL.get('bots-run-auto.yaml') ?? '')).toBeGreaterThan(10);
  });

  it('declares every option of every owned verb', () => {
    expect(reverseProblems(REAL, VERB_SPECS, WAIVERS)).toEqual([]);
  });

  it('gives every CLI verb an owner or a CLI-only record', () => {
    expect(ownerProblems(VERB_SPECS, OWNERS, CLI_ONLY)).toEqual([]);
    expect(Object.keys(VERB_SPECS)).toHaveLength(Object.keys(OWNERS).length + CLI_ONLY.length);
  });

  it('fails when the answer step drops --scope', () => {
    const dropped = new Map(REAL);
    for (const name of RUN) dropped.set(name, (REAL.get(name) ?? '').replace(' [--scope {scope}]', ''));
    const problems = problemsFor(dropped);
    expect(problems.some((problem) => problem.includes('answer --scope'))).toBe(true);
  });

  it('fails when a waiver covers an option a step declares', () => {
    const stale = [...WAIVERS, { verb: 'answer', option: 'scope', reason: 'probe' }];
    const problems = reverseProblems(REAL, VERB_SPECS, stale);
    expect(problems.some((problem) => problem.includes('answer --scope'))).toBe(true);
  });

  it('fails when a CLI verb has neither an owner nor a CLI-only record', () => {
    const grown: VerbSpecs = { ...VERB_SPECS, teleport: { ids: 1, options: [] } };
    const problems = problemsFor(REAL, grown);
    expect(problems.some((problem) => problem.startsWith('teleport'))).toBe(true);
  });
});
