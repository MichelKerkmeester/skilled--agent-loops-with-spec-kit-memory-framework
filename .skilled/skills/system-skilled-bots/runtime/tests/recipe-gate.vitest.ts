// ───────────────────────────────────────────────────────────────────
// MODULE: Recipe Gate Tests
// ───────────────────────────────────────────────────────────────────
//
// Every shipped recipe is filled with its sample values in a temp checkout
// and the definition checker runs on the result, so a broken recipe fails
// here rather than in an operator's repository.

import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';
import { parse as parseYaml } from 'yaml';

import { BOT_ID_PATTERN } from '../lib/definition.js';
import { cleanupTemp, isolatedEnv, tempDir } from './support.js';

const SCRIPTS = resolve(import.meta.dirname, '..', '..', 'scripts');
const HELPER = join(SCRIPTS, 'recipe-instantiate.cjs');
const RECIPES = resolve(import.meta.dirname, '..', '..', 'assets', 'recipes');
// A recipe's definition ships as plain text, not markdown: the skill doc checks
// read every markdown file under assets/ as a skill doc, and a definition's
// {{token}} placeholders are not valid YAML until they are filled.
const RECIPE_DEFINITION = 'bot.txt';
const SHIPPED = ['artifact-hand-off', 'ci-queue-worker', 'clickup-code-review', 'commit-reviewer', 'nightly-report', 'review-then-fix'];

interface Run {
  lines: string[];
  status: number | null;
  stdout: string;
}

/** Run the helper as an operator would, with an environment that hides this checkout's own git settings. */
function run(...args: string[]): Run {
  const result = spawnSync(process.execPath, [HELPER, ...args], { encoding: 'utf8', env: isolatedEnv() });
  return { lines: result.stdout.split('\n').filter((line) => line !== ''), status: result.status, stdout: result.stdout };
}

afterEach(() => cleanupTemp());

describe('WF-13 every shipped recipe passes the checker', () => {
  it('ships the six recipes, each with its plain-text definition and recipe.json and no markdown', () => {
    for (const name of SHIPPED) {
      expect(existsSync(join(RECIPES, name, RECIPE_DEFINITION)), name).toBe(true);
      expect(existsSync(join(RECIPES, name, 'recipe.json')), name).toBe(true);
      expect(readdirSync(join(RECIPES, name)).filter((file) => file.endsWith('.md')), name).toEqual([]);
    }
  }, 120_000);

  it('fills every shipped recipe with its samples and the checker passes each one', () => {
    const result = run('--check');
    expect(result.status).toBe(0);
    for (const name of SHIPPED) expect(result.lines, name).toContain(`PASS: ${name}`);
    expect(result.lines.filter((line) => line.startsWith('FAIL: '))).toEqual([]);
  }, 120_000);

  it('writes a copy that keeps the origin comment and prints the operator commands', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(result.status).toBe(0);

    const bot = readFileSync(join(checkout, 'bots', 'review-bot', 'BOT.md'), 'utf8');
    expect(bot).toContain('# Origin: recipe commit-reviewer 1.0.0.0 ');
    expect(bot).toContain('id: review-bot');
    expect(bot).not.toContain('{{');
    expect(bot).not.toContain('assets/recipes');

    expect(result.lines).toContain('COMMAND: bots secret set github-token');
    expect(result.lines).toContain('COMMAND: bots schedule install review-bot');
  }, 120_000);

  it('refuses to fill a recipe when a required value is missing', () => {
    const checkout = tempDir();
    const result = run('nightly-report', checkout);
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: nightly-report: parameter-missing: bot_id');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);
});

describe('WF-13 unknown key fails the gate and names the recipe', () => {
  it('fails only the recipe whose definition carries an unknown frontmatter key', () => {
    const copy = tempDir();
    cpSync(RECIPES, copy, { recursive: true });
    const bot = join(copy, 'artifact-hand-off', RECIPE_DEFINITION);
    writeFileSync(bot, readFileSync(bot, 'utf8').replace('id: {{bot_id}}\n', 'id: {{bot_id}}\nbogus_key: true\n'));

    const result = run('--check', '--recipes-dir', copy);
    expect(result.status).toBe(1);
    expect(result.stdout).toMatch(/^FAIL: artifact-hand-off: definition\.unknown-key: .*bogus_key/m);
    for (const name of SHIPPED.filter((entry) => entry !== 'artifact-hand-off')) {
      expect(result.lines, name).toContain(`PASS: ${name}`);
    }
  }, 120_000);
});

describe('WF-13 refuses a bot id that is not a valid id', () => {
  it('refuses a parent-relative id and writes nothing', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=../x');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: bot-id-invalid: ../x');
    expect(existsSync(join(checkout, 'x'))).toBe(false);
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('refuses an absolute id and writes nothing', () => {
    const checkout = tempDir();
    const target = join(tempDir(), 'escape');
    const result = run('commit-reviewer', checkout, '--param', `bot_id=${target}`);
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('bot-id-invalid');
    expect(existsSync(target)).toBe(false);
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('refuses an id the definition checker would reject', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=Bad_ID');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: bot-id-invalid: Bad_ID');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('uses the same id rule as the runtime parser', () => {
    const helper = createRequire(import.meta.url)(HELPER) as { BOT_ID_PATTERN: RegExp };
    expect(String(helper.BOT_ID_PATTERN)).toBe(String(BOT_ID_PATTERN));
  }, 120_000);

  it('refuses a bots folder that is a link and writes nothing through it', () => {
    const checkout = tempDir();
    const away = tempDir();
    symlinkSync(away, join(checkout, 'bots'));

    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: bot-path-outside');
    expect(existsSync(join(away, 'review-bot'))).toBe(false);
  }, 120_000);

  it('refuses a bot folder that is a link and writes nothing through it', () => {
    const checkout = tempDir();
    const away = tempDir();
    mkdirSync(join(checkout, 'bots'));
    symlinkSync(away, join(checkout, 'bots', 'review-bot'));

    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: bot-path-outside');
    expect(existsSync(join(away, 'BOT.md'))).toBe(false);
  }, 120_000);

  it('refuses a dangling BOT.md link and writes nothing at its target', () => {
    const checkout = tempDir();
    const away = tempDir();
    const planted = join(away, 'planted.md');
    mkdirSync(join(checkout, 'bots', 'review-bot'), { recursive: true });
    symlinkSync(planted, join(checkout, 'bots', 'review-bot', 'BOT.md'));

    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: bot-path-outside');
    expect(existsSync(planted)).toBe(false);
  }, 120_000);
});

describe('WF-13 refuses a value that could change the frontmatter', () => {
  it('refuses a value holding a line feed and writes nothing', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot', '--param', 'branch=main\nsandbox: none');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: value-invalid: branch');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('refuses a value holding a carriage return and writes nothing', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot', '--param', 'branch=main\rsandbox: none');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: value-invalid: branch');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('refuses a value that would run a shell command in the precheck and writes nothing', () => {
    const checkout = tempDir();
    const result = run('artifact-hand-off', checkout, '--param', 'bot_id=hand-bot', '--param', 'artifact_path=x; id');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: artifact-hand-off: value-invalid: artifact_path');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('keeps a queue name with a comma inside the trigger name', () => {
    const checkout = tempDir();
    const result = run('ci-queue-worker', checkout, '--param', 'bot_id=q-bot', '--param', 'queue_name=ci, extra');
    expect(result.status).toBe(0);

    const bot = readFileSync(join(checkout, 'bots', 'q-bot', 'BOT.md'), 'utf8');
    const frontmatter = parseYaml(bot.split('\n---\n')[0].replace(/^---\n/, '')) as { trigger: Record<string, unknown> };
    expect(Object.keys(frontmatter.trigger).sort()).toEqual(['kind', 'name']);
    expect(frontmatter.trigger.name).toBe('ci, extra');
  }, 120_000);

  it('quotes an artifact path that holds a space in the precheck', () => {
    const checkout = tempDir();
    const result = run('artifact-hand-off', checkout, '--param', 'bot_id=hand-bot', '--param', 'artifact_path=notes/a b.md');
    expect(result.status).toBe(0);

    const bot = readFileSync(join(checkout, 'bots', 'hand-bot', 'BOT.md'), 'utf8');
    expect(bot).toContain('precheck: test -f "notes/a b.md"');
  }, 120_000);
});

describe('WF-13 guards refuse a bad fill or a broken recipe', () => {
  it('refuses a second fill of the same bot id and leaves the first file as it was', () => {
    const checkout = tempDir();
    const first = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(first.status).toBe(0);
    const bot = join(checkout, 'bots', 'review-bot', 'BOT.md');
    const before = readFileSync(bot, 'utf8');

    const second = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(second.status).toBe(2);
    expect(second.stdout).toContain('FAIL: commit-reviewer: bot-exists');
    expect(readFileSync(bot, 'utf8')).toBe(before);
  }, 120_000);

  it('refuses a recipe name the gallery does not ship', () => {
    const checkout = tempDir();
    const result = run('no-such-recipe', checkout, '--param', 'bot_id=x-bot');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: no-such-recipe: recipe-files-missing');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('refuses a parameter the recipe does not declare', () => {
    const checkout = tempDir();
    const result = run('commit-reviewer', checkout, '--param', 'bot_id=review-bot', '--param', 'colour=blue');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('FAIL: commit-reviewer: parameter-unknown: colour');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);

  it('fails the gate for a recipe whose definition lost its origin line', () => {
    const copy = tempDir();
    cpSync(RECIPES, copy, { recursive: true });
    const bot = join(copy, 'nightly-report', RECIPE_DEFINITION);
    const lines = readFileSync(bot, 'utf8').split('\n');
    expect(lines[1].startsWith('# Origin: recipe ')).toBe(true);
    lines.splice(1, 1);
    writeFileSync(bot, lines.join('\n'));

    const result = run('--check', '--recipes-dir', copy);
    expect(result.status).toBe(1);
    expect(result.stdout).toMatch(/^FAIL: nightly-report: origin-missing/m);
  }, 120_000);

  it('fails the gate for a recipe whose parameter gained a fourth key', () => {
    const copy = tempDir();
    cpSync(RECIPES, copy, { recursive: true });
    const path = join(copy, 'nightly-report', 'recipe.json');
    const recipe = JSON.parse(readFileSync(path, 'utf8')) as { parameters: Array<{ hint?: string }> };
    recipe.parameters[1].hint = 'extra';
    writeFileSync(path, JSON.stringify(recipe, null, 2));

    const result = run('--check', '--recipes-dir', copy);
    expect(result.status).toBe(1);
    expect(result.stdout).toMatch(/^FAIL: nightly-report: parameters-invalid/m);
  }, 120_000);

  it('fails the gate for a recipe whose definition uses an undeclared token', () => {
    const copy = tempDir();
    cpSync(RECIPES, copy, { recursive: true });
    const bot = join(copy, 'nightly-report', RECIPE_DEFINITION);
    writeFileSync(bot, `${readFileSync(bot, 'utf8')}Also read {{not_declared}}.\n`);

    const result = run('--check', '--recipes-dir', copy);
    expect(result.status).toBe(1);
    expect(result.stdout).toMatch(/^FAIL: nightly-report: token-unknown/m);
  }, 120_000);

  it('refuses a recipe name that reaches another recipe folder', () => {
    const checkout = tempDir();
    const result = run('../recipes/commit-reviewer', checkout, '--param', 'bot_id=review-bot');
    expect(result.status).toBe(2);
    expect(result.stdout).toContain('recipe-name-mismatch');
    expect(existsSync(join(checkout, 'bots'))).toBe(false);
  }, 120_000);
});
