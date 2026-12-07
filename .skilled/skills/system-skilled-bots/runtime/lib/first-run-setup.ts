// ───────────────────────────────────────────────────────────────────
// MODULE: First-Run Setup (one step table per repository)
// ───────────────────────────────────────────────────────────────────
//
// An operator who wants bots working in a repository needs one command, so
// this table is that command's whole path from nothing to a first bot. Every
// step is re-checked live, so a rerun resumes where the last one stopped
// instead of trusting its own record. Every repository write waits for a
// typed yes from the caller's confirm, so setup never edits a checkout on its
// own. The state root is the tool's own owner-only state, so it is created
// with no question.

import { createHash } from 'node:crypto';
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { basename, dirname, join, resolve, sep } from 'node:path';

import { checkChannel, setupChannel } from './channel-setup.js';
import { CONFIGURED_CHANNELS } from './channel.js';
import { readDefinition } from './definition.js';
import { findOnPath, HOST_TOOLS, installPlan, uninstallPlan } from './host-tools.js';
import { resolveIdentity } from './identity.js';
import { detectSkilledTree, DRAIN_ID } from './installer.js';
import { parseRepoConfig, readRepoConfig } from './repo-config.js';
import {
  checkDocument,
  checkExit,
  checkSteps,
  deleteSetupScope,
  FIRST_RUN_SCOPE,
  isSettled,
  readSetupRecord,
  runSteps,
  updateSetupScope,
} from './setup-steps.js';
import { ensureIdentityState, identityStatePaths, REQUEST_FOLDERS } from './state-root.js';

import type { ChannelSetupOptions, SetupHost, SetupIo, SetupJobs } from './channel-setup.js';
import type { ConfiguredChannel } from './channel.js';
import type { Result } from './repo-config.js';
import type { SecretBackend, SecretStoreOptions } from './secrets.js';
import type {
  CheckDocument,
  CheckRow,
  RunOutcome,
  ScopeRecord,
  SetupStep,
  StepEntry,
  StepState,
} from './setup-steps.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The one command a check document names while a step is left. */
export const FIRST_RUN_NEXT = 'bots setup';

/** The checkout-relative path of the config, with forward slashes, as the record stores it. */
export const CONFIG_FILE = 'bots/config.json';

/** The recipe a first bot is made from when the operator takes the default. */
export const DEFAULT_RECIPE = 'nightly-report';

/** The detail an offer records when the operator said no, so the check stops counting the channel. */
export const CHANNEL_NO = 'operator said no';

/** The detail an offer records when the operator said later, so this run goes on and the channel stays open. */
export const CHANNEL_LATER = 'later';

/** The detail the cargo step records when the operator said no to brew install rust, so the check stops counting it. */
export const CARGO_NO = 'operator said no to brew install rust';

/** The detail the cargo step records on a host with neither cargo nor brew, so the check stops counting it. */
export const CARGO_NONE = 'no cargo and no brew';

/** The reason the screen step records when the operator said no to the build. */
export const SCREEN_NO = 'operator said no to the build';

/** The command that installs the font the screen's window opens in. */
export const FONT_INSTALL = 'brew install --cask font-jetbrains-mono-nerd-font';

/** The detail the font step records when the operator said no to its install, so the check stops counting it. */
export const FONT_NO = 'operator said no to the font install';

/** The detail the font step records on a host without brew, so the check stops counting it. */
export const FONT_NONE = 'no font and no brew';

// A face of the family the window asks for, JetBrainsMono NF, as the brew cask installs it. The
// NL, Mono and Propo variants and the older Complete files are other families, and plain
// JetBrains Mono carries none of the icons, so none of them counts.
const NERD_FONT_FILE = /^JetBrainsMonoNerdFont-[A-Za-z]+\.(ttf|otf)$/;

/** The detail of a drain job that is installed and not enabled. */
export const DRAIN_HELD = 'installed, not enabled';

/**
 * The channel walk each offer hands its yes to, so a test counts the calls
 * instead of linking a chat.
 *
 * The channel walk is its own command with its own record, so this table asks
 * one question per channel and leaves every step to that command.
 */
export interface ChannelSeams {
  /** Runs one channel's own setup, as `bots channel setup` does. */
  setup(options: ChannelSetupOptions): Promise<RunOutcome>;
  /** Reports one channel without asking or writing, as `bots channel setup --check` does. */
  check(options: ChannelSetupOptions): ReturnType<typeof checkChannel>;
}

/** One gallery recipe as its loader returns it, with the definition text its tokens fill. */
export interface Recipe {
  /** The recipe folder name, which its recipe.json repeats. */
  name: string;
  /** The four-part version the recipe declares. */
  version: string;
  /** The one line the gallery prints beside the name. */
  summary: string;
  /** Every token the recipe fills, in the order the operator is asked. */
  parameters: Array<{ name: string; prompt: string; required: boolean }>;
  /** The value an optional parameter falls back to. */
  defaults: Record<string, string>;
  /** The value a parameter falls back to when it has no default. */
  samples: Record<string, string>;
  /** The operator commands the recipe prints once its bot is written. */
  commands: string[];
  /** The recipe's definition text, with its tokens still unfilled. */
  text: string;
}

/** The four exports of the gallery's helper that setup calls. */
export interface RecipeModule {
  /** The shipped gallery folder, used when the caller names none. */
  RECIPES_DIR: string;
  /** The bot id rule the gallery and the definition parser share. */
  BOT_ID_PATTERN: RegExp;
  /** Loads one recipe folder and every rule it must pass, else refuses with a named reason. */
  loadRecipe(recipesDir: string, name: string): { ok: true; value: Recipe } | { ok: false; reason: string; detail: string };
  /** Fills one recipe's tokens, else refuses with a named reason. */
  fillRecipe(
    recipe: Recipe,
    values: Record<string, string>,
  ):
    | { ok: true; value: { botId: string; text: string; commands: string[] } }
    | { ok: false; reason: string; detail: string };
}

// The gallery's own loader and filler are the only rules a recipe passes, so
// setup calls them rather than restating them.
const recipes = createRequire(import.meta.url)('../../scripts/recipe-instantiate.cjs') as RecipeModule;

/** Everything a first-run step asks of the terminal, so a test drives setup with no tty and no prompt. */
export interface FirstRunIo extends SetupIo {
  /**
   * Prints the question and reads one line with echo on.
   *
   * @param question - The line to print before the read.
   * @returns The line entered, else null when nothing could be read.
   */
  ask(question: string): Promise<string | null>;
}

/**
 * The installer's own checker seam shape, so the CLI hands in
 * `defaultSeams().checker` and a test a fake.
 */
export type CheckerSeam = (checkoutRoot: string, env: NodeJS.ProcessEnv) => { exitCode: number; lines: string[] };

/** Everything one first-run verb reads, so the same table serves setup, --check and --plan. */
export interface FirstRunOptions {
  /** The resolved user-level state root. */
  stateRoot: string;
  /** An `owner/name` identity. */
  identity: string;
  /** True when no remote resolves, so the config step proposes the identity key. */
  writeIdentity: boolean;
  /** The checkout the steps write into. */
  checkoutRoot: string;
  /** The tree whose crate a build uses, read at each step so a getter can follow the key the config step writes. */
  skilledTree: string;
  /** The skilledTree value the config proposes, null when .skilled is not linked and the checkout is not a linked worktree. */
  configTree: string | null;
  /** The operator the run is attributed to, or null when none resolved. */
  actor: string | null;
  /** The terminal a step prints to and asks through. */
  io: FirstRunIo;
  /** The host a step reads the clock and the environment from. */
  host: SetupHost;
  /** The install verb a job step calls. */
  jobs: SetupJobs;
  /** The installer's own checker seam, so the CLI hands in `defaultSeams().checker` and a test a fake. */
  checker: CheckerSeam;
  /** The recipe folder the first-bot step lists, when the caller names one. */
  recipesDir?: string;
  /** The template the first-bot step copies when no gallery is present. */
  templatePath?: string;
  /** The channel walk each offer hands its yes to, defaulting to the real setupChannel and checkChannel. */
  channels?: ChannelSeams;
  /** The secret backend the channel setup stores into, so a test stores into the file backend. */
  secretStore?: SecretBackend;
  /** Where the secret store reads its environment and its platform from. */
  secretOptions?: SecretStoreOptions;
  /** The platform and the font folders the font step reads, so a test hands in a fake folder. */
  fonts?: { platform: NodeJS.Platform; folders: string[] };
}

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/** The refusal as one line, so a step detail reads the same whichever helper refused. */
function refusalText(refusal: { reason: string; detail?: string }): string {
  return refusal.detail === undefined ? refusal.reason : `${refusal.reason}: ${refusal.detail}`;
}

/**
 * The sha256 hex digest of a text, so a removal deletes a file only while it
 * still reads as setup left it.
 *
 * @param text - The bytes setup wrote, as text.
 * @returns The digest as lowercase hex.
 */
export function sha256(text: string): string {
  return createHash('sha256').update(text, 'utf8').digest('hex');
}

/**
 * The absolute path of a file setup itself writes, else a refusal.
 *
 * Setup writes and deletes only its own two kinds of file, so a link or a
 * recorded path can never carry a write or a delete out of the checkout. A
 * step that is not there yet is fine, because setup creates the folders it
 * needs.
 *
 * @param checkoutRoot - The repository checkout that holds the bots/ folder.
 * @param rel - The checkout-relative path a step writes or a record names.
 * @returns The absolute path, else a refusal naming the path that is a link.
 */
export function checkoutFile(checkoutRoot: string, rel: string): Result<string> {
  const bot = /^bots\/([^/]+)\/BOT\.md$/.exec(rel);
  const botId = bot === null ? null : bot[1];
  if (rel !== CONFIG_FILE && (botId === null || !recipes.BOT_ID_PATTERN.test(botId))) {
    return { ok: false, reason: 'path-outside', detail: rel };
  }

  const steps = [join(checkoutRoot, 'bots')];
  if (botId !== null) steps.push(join(checkoutRoot, 'bots', botId));
  steps.push(join(checkoutRoot, rel));

  for (const step of steps) {
    let link = false;
    try {
      link = lstatSync(step).isSymbolicLink();
    } catch (error: unknown) {
      if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') continue;
      throw error;
    }
    if (link) return { ok: false, reason: 'path-outside', detail: step };
  }
  return { ok: true, value: join(checkoutRoot, rel) };
}

/**
 * Read the config as the raw object it is, so a proposal can keep a key this
 * module does not model instead of dropping it.
 *
 * A missing file is null, because a repository with no config is the state
 * setup exists to fill. A file that does not parse or does not hold an object
 * is a refusal, so a typo is never replaced by a proposal that forgot it.
 *
 * @param checkoutRoot - The repository checkout that holds the bots/ folder.
 * @returns The parsed object, null when the file is absent, else a refusal.
 */
export function readConfigObject(checkoutRoot: string): Result<Record<string, unknown> | null> {
  const path = join(checkoutRoot, 'bots', 'config.json');
  let text: string;
  try {
    text = readFileSync(path, 'utf8');
  } catch (error: unknown) {
    const code = (error as NodeJS.ErrnoException | null)?.code;
    if (code === 'ENOENT') return { ok: true, value: null };
    return { ok: false, reason: 'config-unreadable', detail: code ?? 'unknown error' };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: 'config-invalid', detail: 'not valid JSON' };
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    return { ok: false, reason: 'config-invalid', detail: 'expected a JSON object' };
  }
  return { ok: true, value: parsed as Record<string, unknown> };
}

/**
 * The identity a repository with no remote is offered.
 *
 * A repository with no remote still needs an owner/name that IDENTITY_PATTERN
 * accepts, and the folder name is the one name it already has. The folder name
 * alone collides across repositories, so a short digest of the real path keeps
 * each one apart while the name stays readable. Every character the pattern
 * rejects becomes a dash, and a name that leaves nothing usable falls back to
 * `repo`, so the proposal is always writable.
 *
 * @param checkoutRoot - The repository checkout to name.
 * @returns A `local/<name>-<digest>` identity.
 */
export function proposedIdentity(checkoutRoot: string): string {
  let real: string;
  try {
    real = realpathSync(checkoutRoot);
  } catch {
    real = resolve(checkoutRoot);
  }
  const cleaned = basename(real).replace(/[^A-Za-z0-9._-]/g, '-');
  const name = cleaned === '' || /^\.+$/.test(cleaned) ? 'repo' : cleaned;
  return `local/${name}-${sha256(real).slice(0, 8)}`;
}

/**
 * The identity this checkout resolves and whether setup has to write it.
 *
 * A committed identity follows the file into forks, so it is written only when
 * no remote supplies one. A refusal other than an unknown identity is returned
 * as it is, because a damaged config must be repaired before setup proposes
 * anything on top of it.
 *
 * @param input - The checkout and the environment the resolver reads.
 * @returns The identity and whether the config step proposes it, else a refusal.
 */
export function firstRunIdentity(input: {
  checkoutRoot: string;
  env: NodeJS.ProcessEnv;
}): Result<{ identity: string; write: boolean }> {
  const config = readRepoConfig(input.checkoutRoot);
  if (!config.ok) return config;
  const resolved = resolveIdentity({ checkoutRoot: input.checkoutRoot, config: config.value, env: input.env });
  if (resolved.ok) return { ok: true, value: { identity: resolved.value.identity, write: false } };
  if (resolved.reason === 'identity-unknown') {
    return { ok: true, value: { identity: proposedIdentity(input.checkoutRoot), write: true } };
  }
  return resolved;
}

/**
 * The tree the config should name, else null when the checkout needs no key.
 *
 * A job must run against a tree that outlives a linked worktree, so a linked
 * `.skilled` names the tree it resolves to and a linked worktree names the
 * main checkout its `.git` file points into. Both are pure file reads, so a
 * check answers the same way with no spawn and no network. A worktree of a
 * bare repository has no main checkout to name, so it names none.
 *
 * @param checkoutRoot - The repository checkout to read.
 * @returns The tree to name, else null when the checkout is self-contained.
 */
export function configTreeFor(checkoutRoot: string): string | null {
  const tree = detectSkilledTree(checkoutRoot);
  if (tree.ok && tree.value.kind === 'symlink') return tree.value.treeRoot;

  const gitPath = join(checkoutRoot, '.git');
  let gitText: string;
  try {
    if (!lstatSync(gitPath).isFile()) return null;
    gitText = readFileSync(gitPath, 'utf8');
  } catch {
    return null;
  }

  const match = /^gitdir:\s*(.+)$/m.exec(gitText);
  if (match === null) return null;
  const gitdir = resolve(checkoutRoot, match[1].trim());
  if (!gitdir.includes(`${sep}worktrees${sep}`)) return null;
  if (basename(resolve(gitdir, '..', '..')) !== '.git') return null;
  return resolve(gitdir, '..', '..', '..');
}

/**
 * The config this checkout would read after setup and what that changes.
 *
 * The proposal is built in one key order, so the JSON an operator is shown
 * reads the same on every run. A key the file already holds is kept and
 * reported instead of overwritten, because an operator who set a value meant
 * it and setup only fills what is missing.
 *
 * @param options - The checkout, the tree to name and the identity to propose.
 * @returns The current object, the next one, the added keys and the kept ones, else a refusal.
 */
export function proposeConfig(options: FirstRunOptions): Result<{
  current: Record<string, unknown> | null;
  next: Record<string, unknown>;
  added: string[];
  kept: string[];
}> {
  const read = readConfigObject(options.checkoutRoot);
  if (!read.ok) return read;
  const current = read.value;

  const proposal: Record<string, unknown> = { defaultIsolation: 'worktree' };
  if (options.configTree !== null) proposal.skilledTree = options.configTree;
  if (options.writeIdentity) proposal.identity = options.identity;

  const added: string[] = [];
  const kept: string[] = [];
  for (const key of Object.keys(proposal)) {
    if (current !== null && key in current) kept.push(key);
    else added.push(key);
  }

  const next: Record<string, unknown> = { ...(current ?? {}) };
  for (const key of added) next[key] = proposal[key];
  return { ok: true, value: { current, next, added, kept } };
}

/**
 * Whether a state needs no further work from this host.
 *
 * A step this host can never do, such as a screen build in a tree with no
 * crate, must not keep the check open, so `unavailable` counts as settled
 * beside the engine's own two states.
 *
 * @param state - The state a live check found.
 * @returns True when the step needs nothing more.
 */
export function firstRunSettled(state: StepState): boolean {
  return isSettled(state) || state === 'unavailable';
}

/**
 * The bot ids a checkout already defines, so a first bot is written only when
 * none exists.
 *
 * @param checkoutRoot - The repository checkout that holds the bots/ folder.
 * @returns The folder names that hold a BOT.md file, sorted.
 */
export function listBotIds(checkoutRoot: string): string[] {
  const botsDir = join(checkoutRoot, 'bots');
  let names: string[];
  try {
    names = readdirSync(botsDir);
  } catch {
    return [];
  }

  const ids: string[] = [];
  for (const name of names) {
    try {
      if (statSync(join(botsDir, name, 'BOT.md')).isFile()) ids.push(name);
    } catch {
      continue;
    }
  }
  return ids.sort();
}

/**
 * The bot ids whose definition starts on a git hook, so the commit trigger is
 * offered only when a bot would use it.
 *
 * A routine renders its own trigger, so a bot that declares one is read from
 * its starts instead of the trigger key it does not carry. A definition that
 * does not parse is left out, because the checker step already reports it and
 * a file setup cannot read must not decide a question.
 *
 * @param checkoutRoot - The repository checkout that holds the bots/ folder.
 * @returns The ids that start on a git hook, sorted.
 */
export function gitHookBots(checkoutRoot: string): string[] {
  const ids: string[] = [];
  for (const id of listBotIds(checkoutRoot)) {
    const definition = readDefinition(join(checkoutRoot, 'bots', id, 'BOT.md'));
    if (!definition.ok) continue;
    const { trigger, routine } = definition.value;
    const hooked =
      trigger.kind === 'git-hook' ||
      (routine !== null && routine.starts.some((start) => start.kind === 'git-hook'));
    if (hooked) ids.push(id);
  }
  return ids;
}

/**
 * Every recipe a gallery folder holds and its loader accepts, so a broken
 * recipe is left out of the menu instead of failing the question.
 *
 * @param recipesDir - The folder that holds one subfolder per recipe.
 * @returns The loaded recipes, sorted by name.
 */
export function listRecipes(recipesDir: string): Recipe[] {
  let names: string[];
  try {
    names = readdirSync(recipesDir);
  } catch {
    return [];
  }

  const gallery: Recipe[] = [];
  for (const name of names.sort()) {
    const loaded = recipes.loadRecipe(recipesDir, name);
    if (loaded.ok) gallery.push(loaded.value);
  }
  return gallery;
}

// ───────────────────────────────────────────────────────────────────
// 3. STEPS
// ───────────────────────────────────────────────────────────────────

/**
 * The state root every later step writes into.
 *
 * The state root is the tool's own owner-only state, created at 0700, so it
 * asks no question. A folder that is already there is left alone, so a rerun
 * after a stopped setup costs one read.
 */
function stateStep(options: FirstRunOptions): SetupStep {
  return {
    id: 'state',
    commands: () => [],
    check: async () => {
      const paths = identityStatePaths(options.stateRoot, options.identity);
      const required = [
        paths.base,
        ...REQUEST_FOLDERS.map((folder) => paths.requests[folder]),
        paths.leases,
        paths.switches,
        paths.needsYou,
        paths.records,
        paths.installs,
        paths.receipts,
        paths.secrets,
        paths.conversations,
      ];
      return required.every((path) => existsSync(path))
        ? { state: 'done', detail: null }
        : { state: 'missing', detail: null };
    },
    apply: async () => {
      ensureIdentityState(options.stateRoot, options.identity);
      return { state: 'done', detail: options.stateRoot, undo: null };
    },
  };
}

/**
 * The repository config every later step reads.
 *
 * The exact JSON is printed before the yes, so an operator approves the bytes
 * that land rather than a summary of them. The proposal is parsed before the
 * question, so a value the reader would refuse costs one line instead of a
 * yes spent on a file that cannot be written. The digest of the bytes written
 * is recorded, so a removal deletes the file only while it still reads as
 * setup left it.
 */
function configStep(options: FirstRunOptions): SetupStep {
  return {
    id: 'config',
    commands: () => [`write ${CONFIG_FILE}`],
    check: async () => {
      const proposal = proposeConfig(options);
      if (!proposal.ok) return { state: 'failed', detail: refusalText(proposal) };
      const { current, added } = proposal.value;
      return current === null || added.length > 0
        ? { state: 'missing', detail: null }
        : { state: 'done', detail: null };
    },
    apply: async () => {
      const proposal = proposeConfig(options);
      if (!proposal.ok) return { state: 'failed', detail: refusalText(proposal) };
      const { current, next, added, kept } = proposal.value;

      options.io.out(`bots: ${CONFIG_FILE} will read:`);
      for (const line of JSON.stringify(next, null, 2).split('\n')) options.io.out(line);
      const existing = current ?? {};
      for (const key of kept) options.io.out(`bots: kept ${key} as ${JSON.stringify(existing[key])}`);

      const parsed = parseRepoConfig(next);
      if (!parsed.ok) return { state: 'failed', detail: refusalText(parsed) };

      if (!(await options.io.confirm([`write ${CONFIG_FILE}`]))) return { state: 'waiting', detail: 'setup-waiting' };

      const text = `${JSON.stringify(next, null, 2)}\n`;
      const target = checkoutFile(options.checkoutRoot, CONFIG_FILE);
      if (!target.ok) return { state: 'failed', detail: `config-path-outside: ${target.detail ?? target.reason}` };
      mkdirSync(dirname(target.value), { recursive: true });
      writeFileSync(target.value, text);
      return {
        state: 'done',
        detail: `added ${added.join(', ')}`,
        undo: null,
        files: [
          current === null
            ? { path: CONFIG_FILE, sha256: sha256(text) }
            : { path: CONFIG_FILE, sha256: sha256(text), keys: added },
        ],
      };
    },
  };
}

/**
 * The first bot, made from a gallery recipe or from the shipped template.
 *
 * The gallery's own loader and filler decide what a recipe may say, so the
 * menu lists only the recipes they accept and the file is the text they
 * filled. The path is checked for a link at every step before the write,
 * because a link would carry the write out of the checkout.
 */
function botStep(options: FirstRunOptions): SetupStep {
  return {
    id: 'bot',
    commands: () => ['write bots/<bot-id>/BOT.md'],
    check: async () => {
      const ids = listBotIds(options.checkoutRoot);
      return ids.length > 0
        ? { state: 'done', detail: `found ${ids.join(', ')}` }
        : { state: 'missing', detail: null };
    },
    apply: async () => {
      const recipesDir = options.recipesDir ?? recipes.RECIPES_DIR;
      const gallery = listRecipes(recipesDir);

      let botId: string;
      let text: string;
      let source: string;

      if (gallery.length > 0) {
        const chosenDefault = gallery.some((recipe) => recipe.name === DEFAULT_RECIPE)
          ? DEFAULT_RECIPE
          : gallery[0].name;
        options.io.out('bots: recipes:');
        for (const recipe of gallery) {
          options.io.out(`  ${recipe.name}${recipe.name === chosenDefault ? ' (default)' : ''}: ${recipe.summary}`);
        }
        const answer = ((await options.io.ask(`Recipe [${chosenDefault}]: `)) ?? '').trim();
        const name = answer || chosenDefault;
        const recipe = gallery.find((entry) => entry.name === name);
        if (recipe === undefined) return { state: 'waiting', detail: `no recipe named ${name}` };

        const values: Record<string, string> = {};
        for (const parameter of recipe.parameters) {
          const fallback = recipe.defaults[parameter.name] ?? recipe.samples[parameter.name];
          const reply = ((await options.io.ask(`${parameter.prompt} [${fallback}]: `)) ?? '').trim();
          values[parameter.name] = reply || fallback;
        }
        const filled = recipes.fillRecipe(recipe, values);
        if (!filled.ok) return { state: 'failed', detail: `${filled.reason}: ${filled.detail}` };
        botId = filled.value.botId;
        text = filled.value.text;
        source = `recipe ${name}`;
      } else {
        // A tree with no gallery still gets the one template the create mode starts from.
        const templatePath =
          options.templatePath ?? join(import.meta.dirname, '..', '..', 'assets', 'bot-template.txt');
        const reply = ((await options.io.ask('Bot id: ')) ?? '').trim();
        if (reply === '') return { state: 'waiting', detail: 'no bot id entered' };
        if (!recipes.BOT_ID_PATTERN.test(reply)) return { state: 'failed', detail: `bot-id-invalid: ${reply}` };
        text = readFileSync(templatePath, 'utf8').replace('id: <your-bot-id>', `id: ${reply}`);
        botId = reply;
        source = 'bot-template.txt';
      }

      const rel = `bots/${botId}/BOT.md`;
      const target = join(options.checkoutRoot, 'bots', botId, 'BOT.md');
      // A link at any of these steps would carry the write out of the checkout.
      for (const step of [join(options.checkoutRoot, 'bots'), dirname(target), target]) {
        let link = false;
        try {
          link = lstatSync(step).isSymbolicLink();
        } catch (error: unknown) {
          if ((error as NodeJS.ErrnoException | null)?.code === 'ENOENT') continue;
          throw error;
        }
        if (link) return { state: 'failed', detail: `bot-path-outside: ${step}` };
      }
      if (existsSync(target)) return { state: 'failed', detail: `bot-exists: ${rel}` };

      options.io.out(`bots: setup will write ${rel}`);
      if (!(await options.io.confirm([`write ${rel}`]))) return { state: 'waiting', detail: 'setup-waiting' };

      mkdirSync(dirname(target), { recursive: true });
      try {
        writeFileSync(target, text, { flag: 'wx' });
      } catch (error: unknown) {
        // The file can appear between the check and the write, and the exclusive flag is what refuses it.
        if ((error as NodeJS.ErrnoException | null)?.code === 'EEXIST') {
          return { state: 'failed', detail: `bot-exists: ${rel}` };
        }
        throw error;
      }
      return {
        state: 'done',
        detail: `wrote ${rel} from ${source}`,
        undo: null,
        files: [{ path: rel, sha256: sha256(text) }],
      };
    },
  };
}

/**
 * The definition checker over the bot the previous step wrote.
 *
 * The checker is the one the installer runs, so a bot it fails would be
 * refused at install, and a failed check stops the run before any job.
 */
function checkerStep(options: FirstRunOptions): SetupStep {
  return {
    id: 'checker',
    commands: () => [],
    check: async () => {
      if (listBotIds(options.checkoutRoot).length === 0) return { state: 'missing', detail: 'no bot to check' };
      const run = options.checker(options.checkoutRoot, options.host.env);
      if (run.exitCode === 0) return { state: 'done', detail: null };
      const failures = run.lines.filter((line) => line.startsWith('FAIL'));
      return {
        state: 'failed',
        detail: failures.length > 0 ? failures.join('; ') : `checker exit ${run.exitCode}`,
      };
    },
    apply: async () => {
      if (listBotIds(options.checkoutRoot).length === 0) return { state: 'failed', detail: 'no bot to check' };
      const run = options.checker(options.checkoutRoot, options.host.env);
      const failures = run.lines.filter((line) => line.startsWith('FAIL'));
      for (const line of failures) options.io.out(line);
      if (run.exitCode === 0) return { state: 'done', detail: null, undo: null };
      return {
        state: 'failed',
        detail: failures.length > 0 ? failures.join('; ') : `checker exit ${run.exitCode}`,
      };
    },
  };
}

/**
 * The drain job, installed and loaded only after one typed yes that names both
 * commands.
 *
 * A first install is held disabled, so one yes names both commands and the job
 * is loaded in the same run. Setup never runs a bot and never installs a bot's
 * own schedule, so this is the only job the table touches. A drain job the
 * operator installed, enabled or not, reads as found, so --remove leaves it.
 * One this setup installed and never finished enabling is its own, and the
 * rerun enables it.
 */
function drainStep(options: FirstRunOptions): SetupStep {
  const install = `bots schedule install ${DRAIN_ID}`;
  const enable = `bots enable ${DRAIN_ID}`;
  const id = `job:${DRAIN_ID}`;
  // Setup owns a held job only while its own entry is unfinished. A finished entry means the operator
  // disabled the job since, and no entry means the operator installed it.
  const ownHeld = (): boolean => {
    if (options.jobs.installed(DRAIN_ID) || options.jobs.present?.(DRAIN_ID) !== true) return false;
    const entry = recordedStep(options, id);
    return entry !== undefined && entry.by === 'setup' && entry.undo?.kind === 'job' && entry.state !== 'done';
  };
  const planned = (): string[] => (ownHeld() ? [enable] : [install, enable]);
  return {
    id,
    commands: planned,
    check: async () => {
      if (options.jobs.installed(DRAIN_ID)) return { state: 'done', detail: null };
      if (ownHeld()) return { state: 'missing', detail: DRAIN_HELD };
      // A job the operator installed and never enabled is theirs, so setup reads it as found and never takes it over.
      if (options.jobs.present?.(DRAIN_ID) === true) return { state: 'done', detail: DRAIN_HELD };
      return { state: 'missing', detail: null };
    },
    apply: async () => {
      const held = ownHeld();
      if (!(await options.io.confirm(planned()))) return { state: 'waiting', detail: 'setup-waiting' };
      if (!held) {
        const installed = options.jobs.install(DRAIN_ID, {});
        if (!installed.ok) return { state: 'failed', detail: refusalText(installed) };
        // The entry lands before the enable, so a run killed between the two still owns its job on the rerun.
        const at = options.host.now().toISOString();
        const written = updateSetupScope(options.stateRoot, options.identity, FIRST_RUN_SCOPE, (current) => ({
          startedAt: current?.startedAt ?? at,
          updatedAt: at,
          steps: {
            ...(current?.steps ?? {}),
            [id]: { state: 'missing', by: 'setup', at, detail: DRAIN_HELD, undo: { kind: 'job', id: DRAIN_ID } },
          },
        }));
        if (!written.ok) {
          options.jobs.uninstall(DRAIN_ID);
          return { state: 'failed', detail: refusalText(written) };
        }
      }
      const enabled = options.jobs.enable(DRAIN_ID);
      if (!enabled.ok) {
        // A job left in place under a refused enable would stay unloaded, so the install is undone and
        // the next run installs and enables the job again. The undo goes only with the job.
        const removed = options.jobs.uninstall(DRAIN_ID);
        return { state: 'failed', detail: refusalText(enabled), ...(removed.ok ? { undo: null } : {}) };
      }
      return { state: 'done', detail: null, undo: { kind: 'job', id: DRAIN_ID } };
    },
  };
}

/**
 * The config key that lets a commit queue a bot, set only when a bot starts on
 * a git hook.
 *
 * The shared hook installer installs every Skilled hook, the pre-commit and
 * pre-push gates included, so setup only sets the key and names the installer
 * command that installs the hook. This step never spawns anything.
 */
function commitTriggerStep(options: FirstRunOptions): SetupStep {
  const command = (): string => `set gitHookTrigger to true in ${CONFIG_FILE}`;
  return {
    id: 'commit-trigger',
    commands: () => [command()],
    check: async () => {
      const ids = gitHookBots(options.checkoutRoot);
      if (ids.length === 0) return { state: 'skipped', detail: 'no bot has a git-hook trigger' };
      const config = readConfigObject(options.checkoutRoot);
      if (!config.ok) return { state: 'failed', detail: refusalText(config) };
      return config.value?.gitHookTrigger === true
        ? { state: 'done', detail: null }
        : { state: 'missing', detail: null };
    },
    apply: async () => {
      const ids = gitHookBots(options.checkoutRoot);
      if (ids.length === 0) return { state: 'skipped', detail: 'no bot has a git-hook trigger' };
      if (!(await options.io.confirm([command()]))) return { state: 'waiting', detail: 'setup-waiting' };

      const read = readConfigObject(options.checkoutRoot);
      if (!read.ok) return { state: 'failed', detail: refusalText(read) };
      const current = read.value;
      const next: Record<string, unknown> = { ...(current ?? {}), gitHookTrigger: true };
      const parsed = parseRepoConfig(next);
      if (!parsed.ok) return { state: 'failed', detail: refusalText(parsed) };

      const text = `${JSON.stringify(next, null, 2)}\n`;
      const target = checkoutFile(options.checkoutRoot, CONFIG_FILE);
      if (!target.ok) return { state: 'failed', detail: `config-path-outside: ${target.detail ?? target.reason}` };
      mkdirSync(dirname(target.value), { recursive: true });
      writeFileSync(target.value, text);
      options.io.out('bots: run bash .skilled/scripts/install-git-hooks.sh from the repository root to install the post-commit hook that queues these bots');
      return {
        state: 'done',
        detail: `for ${ids.join(', ')}`,
        undo: null,
        files: [
          current === null
            ? { path: CONFIG_FILE, sha256: sha256(text) }
            : { path: CONFIG_FILE, sha256: sha256(text), keys: ['gitHookTrigger'] },
        ],
      };
    },
  };
}

/**
 * The screen's skip detail: why the build was left and the one command that builds it later.
 *
 * @param reason - Why the screen was not built.
 * @param build - The cargo command that builds it.
 * @returns The detail the record and the check print.
 */
export function screenLater(reason: string, build: string): string {
  return `${reason}; build it later with ${build}`;
}

/** The first-run entry the record holds for one step, else undefined when the record or the entry is absent. */
function recordedStep(options: FirstRunOptions, id: string): StepEntry | undefined {
  const record = readSetupRecord(options.stateRoot, options.identity);
  return record.ok ? record.value.scopes[FIRST_RUN_SCOPE]?.steps[id] : undefined;
}

/**
 * The cargo a screen build runs, installed on its own so the build cannot lose
 * the undo.
 *
 * The brew undo is recorded the moment brew succeeds, so a build that fails
 * afterwards cannot lose it, and a cargo that was on the machine before setup
 * records no undo, so --remove never uninstalls it. A vendored tree ships no
 * crate, so the step reads skipped there and never asks. A declined brew
 * install or a host with neither cargo nor brew records the step skipped, so
 * the run goes on and the check stops counting it.
 */
function cargoToolStep(options: FirstRunOptions): SetupStep {
  // The tree is read at each call, because the config step earlier in the same run may name another tree.
  const manifest = (): string => join(options.skilledTree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui', 'Cargo.toml');
  const absent = (): string => `no crate to build in ${options.skilledTree}`;

  return {
    id: 'tool:cargo',
    commands: () => {
      if (!existsSync(manifest())) return [];
      if (findOnPath('cargo', options.host.env) !== null) return [];
      const plan = installPlan(HOST_TOOLS.cargo, options.host.env);
      return plan.kind === 'install' ? [plan.command] : [];
    },
    check: async () => {
      if (!existsSync(manifest())) return { state: 'skipped', detail: absent() };
      if (findOnPath('cargo', options.host.env) !== null) return { state: 'done', detail: null };
      const entry = recordedStep(options, 'tool:cargo');
      if (entry?.state === 'skipped' && (entry.detail === CARGO_NO || entry.detail === CARGO_NONE)) {
        return { state: 'skipped', detail: entry.detail };
      }
      return { state: 'missing', detail: null };
    },
    apply: async () => {
      if (!existsSync(manifest())) return { state: 'skipped', detail: absent() };
      if (findOnPath('cargo', options.host.env) !== null) return { state: 'done', detail: null, undo: null };

      const plan = installPlan(HOST_TOOLS.cargo, options.host.env);
      if (plan.kind === 'manual') {
        options.io.out(plan.line);
        return { state: 'skipped', detail: CARGO_NONE };
      }
      if (!(await options.io.confirm([plan.command]))) return { state: 'skipped', detail: CARGO_NO };
      const run = options.host.run(plan.argv);
      if (run.status !== 0) return { state: 'failed', detail: `${plan.command} exited ${String(run.status)}` };
      return { state: 'done', detail: null, undo: { kind: 'brew', tool: 'cargo' } };
    },
  };
}

/**
 * The screen binary, built from the tree's own crate after a typed yes.
 *
 * The tool step before it brings cargo, so this step only builds. The build
 * runs attached to the terminal because it takes minutes and prints its
 * progress, so the operator watches it instead of a silent wait. A vendored
 * tree ships no crate, so the step reads unavailable there and never asks. The
 * screen is optional, so a declined build or a cargo the operator left out
 * records the step skipped with the command that builds it later, and the run
 * goes on to the channels.
 */
function screenStep(options: FirstRunOptions): SetupStep {
  // The tree is read at each call, because the config step earlier in the same run may name another tree.
  const paths = (): { manifest: string; binary: string; build: string; absent: string } => {
    const crate = join(options.skilledTree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui');
    const manifest = join(crate, 'Cargo.toml');
    return {
      manifest,
      binary: join(crate, 'target', 'release', 'bots-ui'),
      build: `cargo build --release --locked --manifest-path ${manifest}`,
      absent: `no .skilled/skills/system-skilled-bots/runtime/bots-tui in ${options.skilledTree}`,
    };
  };
  const argv = (cargo: string, manifest: string): string[] => [cargo, 'build', '--release', '--locked', '--manifest-path', manifest];

  return {
    id: 'screen',
    commands: () => {
      const { manifest, build } = paths();
      return existsSync(manifest) ? [build] : [];
    },
    check: async () => {
      const { manifest, binary, build, absent } = paths();
      if (!existsSync(manifest)) return { state: 'unavailable', detail: absent };
      if (existsSync(binary)) return { state: 'done', detail: null };
      const entry = recordedStep(options, 'screen');
      if (
        entry?.state === 'skipped' &&
        [SCREEN_NO, CARGO_NO, CARGO_NONE].some((reason) => entry.detail === screenLater(reason, build))
      ) {
        return { state: 'skipped', detail: entry.detail };
      }
      return { state: 'missing', detail: null };
    },
    apply: async () => {
      const { manifest, binary, build, absent } = paths();
      if (!existsSync(manifest)) return { state: 'skipped', detail: absent };

      const cargo = findOnPath('cargo', options.host.env);
      if (cargo === null) {
        const tool = recordedStep(options, 'tool:cargo');
        if (tool?.state === 'skipped' && (tool.detail === CARGO_NO || tool.detail === CARGO_NONE)) {
          return { state: 'skipped', detail: screenLater(tool.detail, build) };
        }
        return { state: 'failed', detail: 'cargo is not on PATH' };
      }
      if (!(await options.io.confirm([build]))) return { state: 'skipped', detail: screenLater(SCREEN_NO, build) };

      const status = options.io.runInteractive(argv(cargo, manifest));
      if (status !== 0) return { state: 'failed', detail: `cargo build exited ${String(status)}` };
      return { state: 'done', detail: binary, undo: null };
    },
  };
}

/** The file names in one font folder, empty when the folder is absent. */
function fontFiles(folder: string): string[] {
  try {
    return readdirSync(folder);
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === 'ENOENT' || code === 'ENOTDIR') return [];
    throw error;
  }
}

/**
 * JetBrainsMono Nerd Font, the font the screen's own window opens in.
 *
 * The window opens only on macOS, so the step reads the two macOS font
 * folders and is unavailable elsewhere. The install is a brew cask after a
 * typed yes. A declined install or a host without brew records the step
 * skipped, so the check stops counting it, and the screen still draws its
 * plain marks without the font. The font stays on the machine after
 * --remove, because other apps may use it, so the install records no undo.
 */
function fontStep(options: FirstRunOptions): SetupStep {
  const fonts = (): { platform: NodeJS.Platform; folders: string[] } =>
    options.fonts ?? {
      platform: process.platform,
      folders: [join(options.host.env.HOME ?? homedir(), 'Library', 'Fonts'), '/Library/Fonts'],
    };
  const installed = (): boolean => fonts().folders.some((folder) => fontFiles(folder).some((name) => NERD_FONT_FILE.test(name)));
  const unavailable = 'the font is read from the macOS font folders only';

  return {
    id: 'font',
    commands: () => {
      if (fonts().platform !== 'darwin' || installed()) return [];
      return findOnPath('brew', options.host.env) === null ? [] : [FONT_INSTALL];
    },
    check: async () => {
      if (fonts().platform !== 'darwin') return { state: 'unavailable', detail: unavailable };
      if (installed()) return { state: 'done', detail: null };
      const entry = recordedStep(options, 'font');
      if (entry?.state === 'skipped' && (entry.detail === FONT_NO || entry.detail === FONT_NONE)) {
        return { state: 'skipped', detail: entry.detail };
      }
      return { state: 'missing', detail: FONT_INSTALL };
    },
    apply: async () => {
      if (fonts().platform !== 'darwin') return { state: 'skipped', detail: unavailable };
      if (installed()) return { state: 'done', detail: null, undo: null };

      const brew = findOnPath('brew', options.host.env);
      if (brew === null) {
        options.io.out('bots: install JetBrainsMono Nerd Font from https://formulae.brew.sh/cask/font-jetbrains-mono-nerd-font, then run this again');
        return { state: 'skipped', detail: FONT_NONE };
      }
      if (!(await options.io.confirm([FONT_INSTALL]))) return { state: 'skipped', detail: FONT_NO };
      const run = options.host.run([brew, 'install', '--cask', 'font-jetbrains-mono-nerd-font']);
      if (run.status !== 0) return { state: 'failed', detail: `${FONT_INSTALL} exited ${String(run.status)}` };
      return { state: 'done', detail: null, undo: null };
    },
  };
}

/**
 * One chat channel, offered once and handed to the channel's own command.
 *
 * The channel walk is its own command with its own record, so this step asks
 * one question and counts the answer instead of linking a chat itself. A no is
 * recorded, so the check stops counting the channel. A later lets this run go
 * on and leaves the channel open, because the check reads it live again. The
 * channel keeps its own record scope, so this step adds no undo of its own.
 */
function channelStep(options: FirstRunOptions, channel: ConfiguredChannel): SetupStep {
  const id = `channel:${channel}`;
  const seams: ChannelSeams = options.channels ?? { setup: setupChannel, check: checkChannel };
  const channelOptions = (): ChannelSetupOptions => ({
    stateRoot: options.stateRoot,
    identity: options.identity,
    checkoutRoot: options.checkoutRoot,
    channel,
    actor: options.actor,
    io: options.io,
    host: options.host,
    jobs: options.jobs,
    ...(options.secretStore === undefined ? {} : { secretStore: options.secretStore }),
    ...(options.secretOptions === undefined ? {} : { secretOptions: options.secretOptions }),
  });

  return {
    id,
    commands: () => [`bots channel setup ${channel}`],
    check: async () => {
      const record = readSetupRecord(options.stateRoot, options.identity);
      const entry = record.ok ? record.value.scopes[FIRST_RUN_SCOPE]?.steps[id] : undefined;
      if (entry?.state === 'skipped' && entry.detail === CHANNEL_NO) return { state: 'skipped', detail: CHANNEL_NO };
      const checked = await seams.check(channelOptions());
      if (!checked.ok) return { state: 'missing', detail: refusalText(checked) };
      if (checked.value.exit === 0) return { state: 'done', detail: null };
      // The channel's own check knows which step is pending, so the first-run report carries it
      // rather than a bare missing the operator cannot act on.
      const pending = checked.value.rows.find((row) => row.state !== 'done' && row.state !== 'skipped');
      return { state: 'missing', detail: pending === undefined ? null : `${pending.id}: ${pending.detail ?? pending.state}` };
    },
    apply: async () => {
      const answer = ((await options.io.ask(`Set up ${channel} now? yes, no or later [later]: `)) ?? '').trim();
      if (answer === 'yes') {
        const outcome = await seams.setup(channelOptions());
        if (outcome.kind === 'done') return { state: 'done', detail: null, undo: null };
        if (outcome.kind === 'waiting') {
          return { state: 'waiting', detail: `${outcome.step}: ${outcome.detail ?? 'setup-waiting'}` };
        }
        return { state: 'failed', detail: `${outcome.step}: ${outcome.detail ?? 'failed'}` };
      }
      if (answer === 'no') return { state: 'skipped', detail: CHANNEL_NO };
      return { state: 'skipped', detail: CHANNEL_LATER };
    },
  };
}

/**
 * The first-run step table, in dependency order.
 *
 * The state root comes first because every later step writes into it, and the
 * config follows because every later step reads it. Later steps append to this
 * array, so the order here is the order a run and a plan both walk. The
 * channels come last, one offer each, because a chat is the one part of setup
 * an operator may leave for later.
 *
 * @param options - The checkout, the identity, the terminal and the host.
 * @returns One step per unit of work, in the order a run walks them.
 */
export function firstRunSteps(options: FirstRunOptions): SetupStep[] {
  return [
    stateStep(options),
    configStep(options),
    botStep(options),
    checkerStep(options),
    drainStep(options),
    commitTriggerStep(options),
    cargoToolStep(options),
    screenStep(options),
    fontStep(options),
    ...CONFIGURED_CHANNELS.map((channel) => channelStep(options, channel)),
  ];
}

// ───────────────────────────────────────────────────────────────────
// 4. VERBS
// ───────────────────────────────────────────────────────────────────

/**
 * Take one repository from nothing to a first bot.
 *
 * The steps run in order and stop at the first one that needs the operator.
 * The next run checks every step again and resumes there, so a stopped setup
 * never repeats a write it already made.
 *
 * @param options - The checkout, the identity, the terminal and the host.
 * @returns Done once every step settled, else the step that stopped the run.
 */
export async function setupFirstRun(options: FirstRunOptions): Promise<RunOutcome> {
  const outcome = await runSteps({
    stateRoot: options.stateRoot,
    identity: options.identity,
    scope: FIRST_RUN_SCOPE,
    steps: firstRunSteps(options),
    now: () => options.host.now(),
  });

  // Setup never runs a bot, because a run spends an executor call, so it ends by naming the commands that do.
  if (outcome.kind === 'done') {
    options.io.out('bots: setup done; next:');
    for (const id of listBotIds(options.checkoutRoot)) options.io.out(`  bots run ${id}`);
    options.io.out('  bots status');
  }
  return outcome;
}

/**
 * Report every step of a first run without asking and without writing.
 *
 * Local reads only, so the report answers the same way with no question and no
 * write. `next` names the one command that resumes the work, and the exit is 0
 * only when nothing is left to do.
 *
 * @param options - The checkout, the identity and the state the steps read.
 * @returns The rows, the `--json` document and the exit, else the refusal that stopped the read.
 */
export async function checkFirstRun(
  options: FirstRunOptions,
): Promise<Result<{ rows: CheckRow[]; document: CheckDocument; exit: number }>> {
  const steps = firstRunSteps(options);
  const checked = await checkSteps({
    stateRoot: options.stateRoot,
    identity: options.identity,
    scope: FIRST_RUN_SCOPE,
    steps,
  });
  if (!checked.ok) return { ok: false, reason: checked.reason, detail: checked.detail };
  const rows = checked.value;
  return {
    ok: true,
    value: {
      rows,
      document: checkDocument(FIRST_RUN_SCOPE, rows, FIRST_RUN_NEXT, firstRunSettled),
      exit: checkExit(rows, firstRunSettled),
    },
  };
}

/**
 * Every command the pending steps would run, in step order and without a
 * repeat, so a caller can show one plan before it asks for a yes.
 *
 * @param options - The checkout, the identity and the state the steps read.
 * @returns The commands, else the refusal that stopped the read.
 */
export async function planFirstRun(options: FirstRunOptions): Promise<Result<string[]>> {
  const checked = await checkFirstRun(options);
  if (!checked.ok) return { ok: false, reason: checked.reason, detail: checked.detail };
  const commands: string[] = [];
  for (const row of checked.value.rows) {
    for (const command of row.commands) {
      if (!commands.includes(command)) commands.push(command);
    }
  }
  return { ok: true, value: commands };
}

// ───────────────────────────────────────────────────────────────────
// 5. REMOVE
// ───────────────────────────────────────────────────────────────────

/** One action a removal runs, in plan order, with the command the one yes names. */
type RemoveAction =
  | { step: string; kind: 'job'; id: string; command: string }
  | { step: string; kind: 'delete'; path: string; expect: string; command: string }
  | { step: string; kind: 'trim'; path: string; keys: string[]; expect: string; command: string };

/** The line a file that changed since setup wrote it leaves, so a removal never deletes an operator's edit. */
function keptLine(path: string): string {
  return `bots: kept ${path}: it changed since setup wrote it`;
}

/** The line a path that is not setup's own file leaves, so a removal never follows a link out of the checkout. */
function keptOutsideLine(path: string): string {
  return `bots: kept ${path}: it is not a file setup writes inside this checkout`;
}

/** The text a file reads as, or null when it is gone, so a removal skips what is already gone. */
function readTextOrNull(path: string): string | null {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return null;
  }
}

/** The text a file reads as once setup's keys are gone, in the shape setup wrote it. */
function trimmedText(text: string, keys: string[]): string {
  const value = JSON.parse(text) as Record<string, unknown>;
  for (const key of keys) delete value[key];
  return `${JSON.stringify(value, null, 2)}\n`;
}

/**
 * The text a file reads as while the plan walks, from disk once and then from
 * what the plan expects.
 *
 * A file two steps wrote is compared against the text the later undo leaves,
 * so the earlier step's digest still matches and one yes covers both.
 */
function simulatedText(simulated: Map<string, string | null>, path: string): string | null {
  if (!simulated.has(path)) simulated.set(path, readTextOrNull(path));
  return simulated.get(path) ?? null;
}

/**
 * What a removal reverses, walking the step table backwards.
 *
 * Only a step setup itself did is in the plan, so a tool the operator already
 * had is never uninstalled and a file setup never wrote is never deleted. The
 * plan simulates each file as it goes, so one yes covers commands that will
 * all apply. The state root, the records, memory and every secret are never
 * part of the plan, because setup wrote none of them as a repository file.
 */
function removalPlan(options: FirstRunOptions, scope: ScopeRecord): { actions: RemoveAction[]; tools: string[] } {
  const actions: RemoveAction[] = [];
  const tools: string[] = [];
  const simulated = new Map<string, string | null>();

  for (const id of firstRunSteps(options).map((step) => step.id).reverse()) {
    const entry = scope.steps[id];
    if (entry === undefined || entry.by !== 'setup') continue;

    for (const file of entry.files ?? []) {
      const target = checkoutFile(options.checkoutRoot, file.path);
      if (!target.ok) {
        options.io.out(keptOutsideLine(file.path));
        continue;
      }
      const text = simulatedText(simulated, target.value);
      if (text === null) continue;
      if (sha256(text) !== file.sha256) {
        options.io.out(keptLine(file.path));
        continue;
      }
      if (file.keys === undefined) {
        actions.push({ step: id, kind: 'delete', path: file.path, expect: file.sha256, command: `delete ${file.path}` });
        simulated.set(target.value, null);
      } else {
        actions.push({
          step: id,
          kind: 'trim',
          path: file.path,
          keys: file.keys,
          expect: file.sha256,
          command: `remove ${file.keys.join(', ')} from ${file.path}`,
        });
        simulated.set(target.value, trimmedText(text, file.keys));
      }
    }

    const undo = entry.undo;
    if (undo !== null && undo.kind === 'job') {
      actions.push({ step: id, kind: 'job', id: undo.id, command: `bots schedule uninstall ${undo.id}` });
    } else if (undo !== null && undo.kind === 'brew') {
      // A tool that was on the machine before setup records no brew undo, so it is never uninstalled.
      tools.push(undo.tool);
    }

    if (id.startsWith('channel:')) {
      const channel = id.slice('channel:'.length);
      options.io.out(`bots: ${channel} stays set up; bots channel setup ${channel} --remove undoes it`);
    }
  }

  return { actions, tools };
}

/**
 * Reverse what setup itself did for this repository, one confirmed plan at a
 * time.
 *
 * Only a step the record calls setup's own is in the plan, so a file the
 * operator edited after setup wrote it is kept and a tool that was on the
 * machine before setup is never uninstalled. The plan runs in reverse table
 * order, because the commit trigger goes before the config it edited and the
 * job goes before the bot it runs. One yes covers every command that needs no
 * package manager, and each tool setup installed asks on its own, because an
 * uninstall is the operator's call and never a side effect of removing a
 * repository. A failed undo stops the run after the record already dropped
 * what succeeded, so a rerun resumes with what is left.
 *
 * @param options - The checkout, the identity, the terminal and the host.
 * @returns Done once the plan is empty or undone, else what stopped the run.
 */
export async function removeFirstRun(options: FirstRunOptions): Promise<RunOutcome> {
  const record = readSetupRecord(options.stateRoot, options.identity);
  if (!record.ok) return { kind: 'failed', step: 'remove', detail: refusalText(record) };
  const scope = record.value.scopes[FIRST_RUN_SCOPE];
  if (scope === undefined) {
    options.io.out('bots: nothing to remove for this repository');
    return { kind: 'done' };
  }

  const plan = removalPlan(options, scope);
  const commands = plan.actions.map((action) => action.command);
  if (commands.length > 0 && !(await options.io.confirm(commands))) {
    options.io.out('bots: nothing changed');
    return { kind: 'waiting', step: 'remove', detail: 'setup-waiting' };
  }

  for (const [index, action] of plan.actions.entries()) {
    if (action.kind === 'job') {
      const uninstalled = options.jobs.uninstall(action.id);
      if (!uninstalled.ok) return { kind: 'failed', step: 'remove', detail: refusalText(uninstalled) };
    } else if (action.kind === 'delete') {
      const target = checkoutFile(options.checkoutRoot, action.path);
      if (!target.ok) {
        options.io.out(keptOutsideLine(action.path));
      } else {
        const text = readTextOrNull(target.value);
        if (text === null || sha256(text) !== action.expect) {
          options.io.out(keptLine(action.path));
        } else {
          rmSync(target.value);
          // Only an empty folder goes, so a folder that still holds a bot or a config stays.
          for (const folder of [dirname(target.value), join(options.checkoutRoot, 'bots')]) {
            try {
              rmdirSync(folder);
            } catch {
              // A folder that still holds a file is left as it is.
            }
          }
        }
      }
    } else {
      const target = checkoutFile(options.checkoutRoot, action.path);
      if (!target.ok) {
        options.io.out(keptOutsideLine(action.path));
      } else {
        const text = readTextOrNull(target.value);
        if (text === null || sha256(text) !== action.expect) options.io.out(keptLine(action.path));
        else writeFileSync(target.value, trimmedText(text, action.keys));
      }
    }

    // The entry goes once its last action ran, so a rerun after a failure resumes with what is left.
    const next = plan.actions.at(index + 1);
    if (next !== undefined && next.step === action.step) continue;
    const written = updateSetupScope(options.stateRoot, options.identity, FIRST_RUN_SCOPE, (current) => {
      if (current === null) return null;
      const steps = { ...current.steps };
      delete steps[action.step];
      return { ...current, updatedAt: options.host.now().toISOString(), steps };
    });
    if (!written.ok) return { kind: 'failed', step: 'remove', detail: refusalText(written) };
  }

  for (const tool of plan.tools) {
    if (tool !== 'cargo') continue;
    const uninstall = uninstallPlan(HOST_TOOLS[tool as 'cargo'], options.host.env);
    if (uninstall.kind === 'manual') {
      options.io.out(uninstall.line);
      continue;
    }
    if (!(await options.io.confirm([uninstall.command]))) {
      options.io.out(`bots: kept ${HOST_TOOLS.cargo.formula}`);
      continue;
    }
    const run = options.host.run(uninstall.argv);
    // A failed uninstall keeps the scope and its tool entry, so a rerun still has something to undo.
    if (run.status !== 0) {
      return { kind: 'failed', step: 'remove', detail: `${uninstall.command} exited ${String(run.status)}` };
    }
  }

  const deleted = deleteSetupScope(options.stateRoot, options.identity, FIRST_RUN_SCOPE);
  if (!deleted.ok) return { kind: 'failed', step: 'remove', detail: refusalText(deleted) };
  options.io.out(`bots: the state root stays at ${options.stateRoot}; remove it by hand if you no longer need it`);
  return { kind: 'done' };
}
