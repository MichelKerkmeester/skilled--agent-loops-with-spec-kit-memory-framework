#!/usr/bin/env node
// ───────────────────────────────────────────────────────────────────
// MODULE: Recipe Instantiate
// ───────────────────────────────────────────────────────────────────
//
// A recipe is copied at creation, so a broken recipe would only fail in an
// operator's repository, long after it shipped. This helper fills one
// recipe's tokens for a new bot, and its gate fills every shipped recipe
// into a fresh temp checkout and runs the definition checker on the result,
// so a recipe the runtime would refuse fails here first and the failure
// names the recipe.
//
// Usage:
//   node recipe-instantiate.cjs <recipe-name> <checkout-root> [--samples]
//     [--param <name>=<value>]... [--recipes-dir <path>]
//   node recipe-instantiate.cjs --check [--recipes-dir <path>]
//
// Output: `WROTE: <path>` and one `COMMAND: <command>` line per operator
// command on a fill, or one `PASS: <recipe-name>` or
// `FAIL: <recipe-name>: <reason>: <detail>` line per recipe on the gate.
// Exit 0 on success, 1 when a recipe fails the gate, 2 on a refusal or a
// usage error.

'use strict';

const { spawnSync } = require('node:child_process');
const { existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { dirname, isAbsolute, join, relative, resolve } = require('node:path');

// ───────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────────

const RECIPES_DIR = resolve(__dirname, '..', 'assets', 'recipes');
const CHECKER = join(__dirname, 'bot-check.cjs');
const RECIPE_FILE = 'recipe.json';
// A recipe keeps its definition as plain text: its {{token}} placeholders are not
// valid YAML until they are filled, and a markdown file under assets/ is read as
// a skill doc by the doc checks. The filled copy is installed as BOT.md.
const RECIPE_DEFINITION_FILE = 'bot.txt';
const DEFINITION_FILE = 'BOT.md';
const RECIPE_KEYS = Object.freeze(['name', 'version', 'summary', 'parameters', 'defaults', 'samples', 'commands']);
const PARAMETER_KEYS = Object.freeze(['name', 'prompt', 'required']);
const VERSION_PATTERN = /^\d+\.\d+\.\d+\.\d+$/;
// The bot id rule, copied from BOT_ID_PATTERN in runtime/lib/definition.ts, which
// scripts/bot-check.cjs enforces through the runtime's definition parser. The gate
// test holds the two patterns equal, so the copy cannot drift.
const BOT_ID_PATTERN = /^[a-z0-9][a-z0-9-]*$/;
const PARAMETER_NAME_PATTERN = /^[a-z][a-z0-9_]*$/;
const TOKEN_PATTERN = /\{\{([a-z][a-z0-9_]*)\}\}/g;
// A value lands inside a quoted YAML scalar or a quoted shell word, so it may hold no quote, backslash or expansion character.
const VALUE_PATTERN = /^[A-Za-z0-9 ._\/*,@+-]+$/;
const ORIGIN_PREFIX = '# Origin: recipe ';
const GATE_IDENTITY = '{"identity": "local/recipes"}';
const USAGE = 'FAIL: usage: node recipe-instantiate.cjs <recipe-name> <checkout-root> [--samples] [--param <name>=<value>]... [--recipes-dir <path>] | --check [--recipes-dir <path>]';

// ───────────────────────────────────────────────────────────────────
// 2. LOADING AND VALIDATION
// ───────────────────────────────────────────────────────────────────

function refuse(reason, detail) {
  return { ok: false, reason, detail };
}

function isPlainObject(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function sameKeys(object, expected) {
  const actual = Object.keys(object).sort();
  const wanted = [...expected].sort();
  return actual.length === wanted.length && actual.every((key, index) => key === wanted[index]);
}

function describeKeys(object, expected) {
  const actual = Object.keys(object);
  const missing = expected.filter((key) => !actual.includes(key));
  const unexpected = actual.filter((key) => !expected.includes(key));
  const parts = [];
  if (missing.length > 0) parts.push(`missing ${missing.join(', ')}`);
  if (unexpected.length > 0) parts.push(`unexpected ${unexpected.join(', ')}`);
  return parts.length === 0 ? 'the keys differ' : parts.join(' and ');
}

function tokensIn(text) {
  const names = [];
  for (const match of text.matchAll(TOKEN_PATTERN)) names.push(match[1]);
  return names;
}

/**
 * Load one recipe folder and validate every rule the gate relies on.
 *
 * @param {string} recipesDir - The folder that holds one subfolder per recipe.
 * @param {string} name - The recipe folder name, which must match its "name".
 * @returns {{ok: true, value: object} | {ok: false, reason: string, detail: string}}
 */
function loadRecipe(recipesDir, name) {
  const folder = join(recipesDir, name);
  const missing = [RECIPE_DEFINITION_FILE, RECIPE_FILE].filter((file) => !existsSync(join(folder, file)));
  if (missing.length > 0) return refuse('recipe-files-missing', missing.join(', '));

  let text;
  try {
    text = readFileSync(join(folder, RECIPE_DEFINITION_FILE), 'utf8');
  } catch (error) {
    return refuse('recipe-files-missing', `${RECIPE_DEFINITION_FILE} is not readable`);
  }

  let recipe;
  try {
    recipe = JSON.parse(readFileSync(join(folder, RECIPE_FILE), 'utf8'));
  } catch (error) {
    return refuse('recipe-json-invalid', error && error.message ? error.message : String(error));
  }
  if (!isPlainObject(recipe)) return refuse('recipe-json-invalid', 'the file does not hold a JSON object');

  if (!sameKeys(recipe, RECIPE_KEYS)) return refuse('recipe-keys-invalid', describeKeys(recipe, RECIPE_KEYS));
  if (recipe.name !== name) return refuse('recipe-name-mismatch', String(recipe.name));
  if (typeof recipe.version !== 'string' || !VERSION_PATTERN.test(recipe.version)) {
    return refuse('recipe-version-invalid', String(recipe.version));
  }

  const parameters = recipe.parameters;
  if (!Array.isArray(parameters) || parameters.length === 0) {
    return refuse('parameters-invalid', '"parameters" is not a non-empty array');
  }
  const names = [];
  for (let index = 0; index < parameters.length; index += 1) {
    const parameter = parameters[index];
    const where = `parameters[${index}]`;
    if (!isPlainObject(parameter) || !sameKeys(parameter, PARAMETER_KEYS)) {
      return refuse('parameters-invalid', `${where} does not hold exactly name, prompt and required`);
    }
    if (typeof parameter.name !== 'string' || !PARAMETER_NAME_PATTERN.test(parameter.name)) {
      return refuse('parameters-invalid', `${where}.name is not a lowercase name`);
    }
    if (names.includes(parameter.name)) return refuse('parameters-invalid', `${where}.name repeats ${parameter.name}`);
    if (typeof parameter.prompt !== 'string' || parameter.prompt.length === 0) {
      return refuse('parameters-invalid', `${where}.prompt is not a non-empty string`);
    }
    if (typeof parameter.required !== 'boolean') return refuse('parameters-invalid', `${where}.required is not a boolean`);
    names.push(parameter.name);
  }
  if (parameters[0].name !== 'bot_id' || parameters[0].required !== true) {
    return refuse('parameters-invalid', 'the first parameter is not bot_id with required true');
  }

  const optional = parameters.filter((parameter) => parameter.required === false).map((parameter) => parameter.name);
  if (!isPlainObject(recipe.defaults) || !sameKeys(recipe.defaults, optional)) {
    return refuse('defaults-invalid', `"defaults" must hold exactly ${optional.length === 0 ? 'no key' : optional.join(', ')}`);
  }
  for (const key of optional) {
    if (typeof recipe.defaults[key] !== 'string') return refuse('defaults-invalid', `defaults.${key} is not a string`);
  }

  if (!isPlainObject(recipe.samples) || !sameKeys(recipe.samples, names)) {
    return refuse('samples-invalid', `"samples" must hold exactly ${names.join(', ')}`);
  }
  for (const key of names) {
    if (typeof recipe.samples[key] !== 'string') return refuse('samples-invalid', `samples.${key} is not a string`);
  }

  if (!Array.isArray(recipe.commands) || recipe.commands.length === 0) {
    return refuse('commands-invalid', '"commands" is not a non-empty array');
  }
  for (let index = 0; index < recipe.commands.length; index += 1) {
    const command = recipe.commands[index];
    if (typeof command !== 'string' || !command.startsWith('bots ')) {
      return refuse('commands-invalid', `commands[${index}] does not start with "bots "`);
    }
  }

  const declared = new Set(names);
  const used = new Set();
  const sources = [text, ...recipe.commands];
  for (const source of sources) {
    for (const token of tokensIn(source)) {
      if (!declared.has(token)) return refuse('token-unknown', `{{${token}}}`);
      used.add(token);
    }
  }
  for (const name of names) {
    if (!used.has(name)) return refuse('parameter-unused', name);
  }

  const origin = `${ORIGIN_PREFIX}${recipe.name} ${recipe.version} `;
  const lines = text.split(/\r?\n/);
  if (lines.length < 2 || !lines[1].startsWith(origin)) return refuse('origin-missing', origin.trimEnd());

  return { ok: true, value: { ...recipe, text } };
}

// ───────────────────────────────────────────────────────────────────
// 3. FILLING
// ───────────────────────────────────────────────────────────────────

/**
 * Fill one recipe's tokens with a value per parameter.
 *
 * @param {object} recipe - A recipe from loadRecipe, carrying its definition text.
 * @param {Record<string, string>} values - A value per parameter name.
 * @returns {{ok: true, value: {botId: string, text: string, commands: string[]}} | {ok: false, reason: string, detail: string}}
 */
function fillRecipe(recipe, values) {
  const declared = recipe.parameters.map((parameter) => parameter.name);
  for (const key of Object.keys(values)) {
    if (!declared.includes(key)) return refuse('parameter-unknown', key);
  }

  const filled = {};
  for (const parameter of recipe.parameters) {
    const supplied = Object.prototype.hasOwnProperty.call(values, parameter.name) ? values[parameter.name] : undefined;
    let value = supplied;
    if (value === undefined) {
      if (parameter.required) return refuse('parameter-missing', parameter.name);
      value = recipe.defaults[parameter.name];
    }
    if (typeof value !== 'string') return refuse('value-invalid', parameter.name);
    if (value.includes('\n') || value.includes('\r') || value.includes('{{') || value.includes('}}')) {
      return refuse('value-invalid', parameter.name);
    }
    if (!VALUE_PATTERN.test(value)) return refuse('value-invalid', parameter.name);
    filled[parameter.name] = value;
  }

  if (!BOT_ID_PATTERN.test(filled.bot_id)) return refuse('bot-id-invalid', filled.bot_id);

  const fill = (text) => text.replace(TOKEN_PATTERN, (match, name) => (
    Object.prototype.hasOwnProperty.call(filled, name) ? filled[name] : match
  ));

  return {
    ok: true,
    value: {
      botId: filled.bot_id,
      text: fill(recipe.text),
      commands: recipe.commands.map((command) => fill(command)),
    },
  };
}

// ───────────────────────────────────────────────────────────────────
// 4. GATE
// ───────────────────────────────────────────────────────────────────

/**
 * Fill every shipped recipe into a fresh temp checkout and run the checker.
 *
 * @param {{recipesDir?: string}} [options]
 * @returns {{lines: string[], exitCode: 0|1|2}}
 */
function checkRecipes(options = {}) {
  const recipesDir = options.recipesDir ?? RECIPES_DIR;
  if (!existsSync(recipesDir) || !statSync(recipesDir).isDirectory()) {
    return { lines: [`FAIL: recipes-missing: ${recipesDir}`], exitCode: 2 };
  }

  let names;
  try {
    names = readdirSync(recipesDir, { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name)
      .sort();
  } catch (error) {
    return { lines: [`FAIL: recipes-missing: ${recipesDir}`], exitCode: 2 };
  }
  if (names.length === 0) return { lines: [`FAIL: recipes-missing: ${recipesDir}`], exitCode: 2 };

  const lines = [];
  let failed = false;

  for (const name of names) {
    const loaded = loadRecipe(recipesDir, name);
    if (!loaded.ok) {
      failed = true;
      lines.push(`FAIL: ${name}: ${loaded.reason}: ${loaded.detail}`);
      continue;
    }

    const filled = fillRecipe(loaded.value, loaded.value.samples);
    if (!filled.ok) {
      failed = true;
      lines.push(`FAIL: ${name}: ${filled.reason}: ${filled.detail}`);
      continue;
    }

    const checkout = mkdtempSync(join(tmpdir(), 'recipe-gate-'));
    try {
      mkdirSync(join(checkout, 'bots'), { recursive: true });
      writeFileSync(join(checkout, 'bots', 'config.json'), GATE_IDENTITY);
      const target = join(checkout, 'bots', filled.value.botId, DEFINITION_FILE);
      mkdirSync(dirname(target), { recursive: true });
      writeFileSync(target, filled.value.text);

      const result = spawnSync(process.execPath, [CHECKER, checkout], { env: process.env, encoding: 'utf8' });
      if (result.status === 0) {
        lines.push(`PASS: ${name}`);
        continue;
      }

      failed = true;
      const output = `${result.stdout ?? ''}${result.stderr ?? ''}`.split(/\r?\n/);
      const failures = output.filter((line) => line.startsWith('FAIL: ')).map((line) => line.slice('FAIL: '.length));
      if (failures.length === 0) {
        const code = result.status === null
          ? (result.error && result.error.code ? result.error.code : 'null')
          : result.status;
        lines.push(`FAIL: ${name}: checker-exit: ${code}`);
      } else {
        for (const failure of failures) lines.push(`FAIL: ${name}: ${failure}`);
      }
    } finally {
      rmSync(checkout, { recursive: true, force: true });
    }
  }

  return { lines, exitCode: failed ? 1 : 0 };
}

// ───────────────────────────────────────────────────────────────────
// 5. CLI
// ───────────────────────────────────────────────────────────────────

function parseArgs(argv) {
  const options = { check: false, samples: false, recipesDir: null, params: {}, positional: [] };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === '--check') {
      options.check = true;
      continue;
    }
    if (arg === '--samples') {
      options.samples = true;
      continue;
    }
    if (arg === '--recipes-dir') {
      const value = argv[index + 1];
      if (value === undefined) return null;
      options.recipesDir = value;
      index += 1;
      continue;
    }
    if (arg === '--param') {
      const value = argv[index + 1];
      if (value === undefined) return null;
      const split = value.indexOf('=');
      if (split <= 0) return null;
      options.params[value.slice(0, split)] = value.slice(split + 1);
      index += 1;
      continue;
    }
    if (arg.startsWith('-')) return null;
    options.positional.push(arg);
  }
  return options;
}

function usage() {
  console.log(USAGE);
  return 2;
}

function refuseLine(recipeName, refusal) {
  console.log(`FAIL: ${recipeName}: ${refusal.reason}: ${refusal.detail}`);
  return 2;
}

function main(argv) {
  const options = parseArgs(argv);
  if (options === null) return usage();

  if (options.check) {
    if (options.positional.length > 0 || options.samples || Object.keys(options.params).length > 0) return usage();
    const result = checkRecipes({ recipesDir: options.recipesDir ?? RECIPES_DIR });
    for (const line of result.lines) console.log(line);
    return result.exitCode;
  }

  if (options.positional.length !== 2) return usage();
  const [recipeName, checkoutRoot] = options.positional;
  const recipesDir = options.recipesDir ?? RECIPES_DIR;

  const loaded = loadRecipe(recipesDir, recipeName);
  if (!loaded.ok) return refuseLine(recipeName, loaded);

  const values = options.samples ? { ...loaded.value.samples } : {};
  Object.assign(values, options.params);
  const filled = fillRecipe(loaded.value, values);
  if (!filled.ok) return refuseLine(recipeName, filled);

  const botsDir = resolve(checkoutRoot, 'bots');
  const target = resolve(botsDir, filled.value.botId, DEFINITION_FILE);
  const fromBots = relative(botsDir, target);
  if (fromBots.startsWith('..') || isAbsolute(fromBots)) {
    return refuseLine(recipeName, { reason: 'bot-path-outside', detail: target });
  }
  // A link at any of these three steps would carry the write out of the checkout's bots folder.
  for (const step of [botsDir, dirname(target), target]) {
    let stats;
    try {
      stats = lstatSync(step);
    } catch (error) {
      if (error && error.code === 'ENOENT') continue;
      throw error;
    }
    if (stats.isSymbolicLink()) return refuseLine(recipeName, { reason: 'bot-path-outside', detail: step });
  }
  if (existsSync(target)) return refuseLine(recipeName, { reason: 'bot-exists', detail: target });

  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, filled.value.text, { flag: 'wx' });
  console.log(`WROTE: ${target}`);
  for (const command of filled.value.commands) console.log(`COMMAND: ${command}`);
  return 0;
}

if (require.main === module) {
  process.exitCode = main(process.argv.slice(2));
}

module.exports = { RECIPES_DIR, BOT_ID_PATTERN, VALUE_PATTERN, loadRecipe, fillRecipe, checkRecipes };
