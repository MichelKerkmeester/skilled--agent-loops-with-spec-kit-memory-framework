#!/usr/bin/env node
'use strict';
// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI
// ───────────────────────────────────────────────────────────────────
//
// Front door for file-defined bots.
//
// A thin CLI over the bots runtime: it parses one verb and one id, refuses a
// misspelled option loudly, and hands the work to the runtime modules, which
// hold every rule. Run outcomes map to distinct exit codes, so a caller can
// tell a run that was refused before dispatch from one that broke and from
// one that parked a question for the operator.

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const RUNTIME = path.resolve(__dirname, '..', 'skills', 'system-skilled-bots', 'runtime');
const DEFAULT_SKILLED_TREE = path.resolve(__dirname, '..', '..');

// Stage one of bots setup, which needs no installed package, so the verb can start on a checkout
// whose node_modules folders are missing.
const SETUP_BOOTSTRAP = path.resolve(__dirname, '..', 'skills', 'system-skilled-bots', 'scripts', 'setup-bootstrap.cjs');

const USAGE = [
  'usage: bots <verb> [id] [--repo <path>] [--skilled-tree <path>]',
  '       a bare -- ends the options, so free text that starts with a dash can follow it',
  '',
  'verbs:',
  '  run <id> [--schedule-index <n>] [--as <name>]',
  '                 run one bot now, in the shared checkout or, for a worktree',
  '                 bot, in its own worktree; only the installed schedule passes',
  '                 --schedule-index, so the run records the slot it fired for',
  '  disable <id>   stop every run of a bot until enabled, and its installed schedule',
  '  enable <id>    lift a disable; for an installed schedule, recheck it and let it fire',
  '  pause <id>     hold a bot\'s runs after the lease until resumed',
  '  resume <id>    lift a pause (not the resume of a parked run)',
  '  inbox [--json] [--all]',
  '  inbox --json --with <status,activity,routines>',
  '                 list open and expired needs-you items, each with the kind of',
  '                 action it approves, the rung that made the bot ask and the',
  '                 scope granted; --all adds the answered ones, --json prints one document',
  '  enqueue <id> --source <name> (--event-id <id> | --key <key>)',
  '                 [--prompt <text>] [--origin <text>] [--fired-slot <slot>]',
  '                 queue one run request; an event sent twice is a duplicate',
  '  enqueue --git-commit <sha>',
  '                 queue one request per bot with a git-hook trigger, when',
  '                 bots/config.json sets gitHookTrigger (the post-commit hook)',
  '  drain [--scheduled]',
  '                 claim every queued request once, run it, and route the outcome;',
  '                 --scheduled backs off after a setup fault (the drain job uses it)',
  '  schedule install <id> [--full-access] [--port <n>] [--team <id>]',
  '                 install a cron bot\'s schedule, held disabled until bots enable;',
  '                 the id drain installs this repository\'s queue-drain job',
  '                 the id listen:<channel> a kept-alive listener for that channel',
  '                 and the id intake:<provider> a kept-alive webhook listener',
  '                 that binds --port, from 1024 to 65535, else the port its last install',
  '                 recorded, else 47800; a port another installed intake holds is refused',
  '                 --team names the ClickUp team intake:clickup polls on a bot\'s poll start, kept on reinstall',
  '                 --full-access lets a definition\'s danger-full-access sandbox run',
  '                 and needs a tty',
  '  schedule uninstall <id>',
  '                 remove a schedule and sweep this repository\'s orphaned ones',
  '  schedule preview <id>',
  '                 print a cron bot\'s next five fire times in the local zone; writes nothing',
  '  answer <item-id> <text> [--as <name>] [--scope once|deny|always] [--expires <hours>]',
  '                 answer a needs-you item and queue the run that continues it, or',
  '                 confirm or reject a memory or skill proposal, or dismiss a failure',
  '                 notice; --as records who answered',
  '                 and needs a tty unless it is you; --scope records what the',
  '                 answer grants, once or deny, and a NO with no --scope records',
  '                 deny; --scope always approves the item once and lets its bot',
  '                 act on that kind of action without asking for --expires hours,',
  '                 1 to 24, which it needs; conversation is refused grant-scope-unsupported',
  '  grants list [--json]',
  '                 list each live standing grant with its bot, kind and expiry',
  '  grants revoke <grant-id>',
  '                 end one standing grant now, so its bot asks again; both grant',
  '                 verbs are refused inside a bot run',
  '  skill propose <run-id> [--name <skill-name>]',
  '                 write a draft SKILL.md and a proposal.json from one finished run',
  '                 into the state root and raise one review item to answer with',
  '                 confirm or reject; --name defaults to the run\'s bot id, and a',
  '                 confirm installs the draft as .skilled/skills/<name>/SKILL.md',
  '  chat <id> [--message <text> | --transcript [--json] | --list [--json]] [--conversation <name>]',
  '                 talk to a bot: each message is one run, and its reply is the next',
  '                 line of the conversation file. With neither option it opens a loop',
  '                 that /exit or /quit leaves. --message - reads the text from stdin,',
  '                 and a message that starts with @<bot-id> or @<alias> goes to that bot',
  '  chat <id> --rename <title> [--conversation <name>]',
  '                 give one conversation the title its list shows; without one a',
  '                 conversation is called by its first message. A reset, a delete or',
  '                 a prune drops the title with the conversation',
  '  chat <id> --search <text> [--json]',
  '                 print every stored message of the bot\'s conversations that holds',
  '                 the text, literal and ignoring case, newest first',
  '  chat <id> (--reset | --delete) [--conversation <name>]',
  '                 remove one conversation\'s file; memory is never touched',
  '  chat <id> --prune --older-than <days>',
  '                 remove every conversation of the bot whose newest message is older',
  '                 than the given whole number of days; nothing expires on its own.',
  '                 --reset, --delete and --prune are refused inside a bot run',
  '  remember <fact> [--bot <id>] [--type <type>] [--as <name>]',
  '                 add one fact to the shared memory file, or with --bot to that',
  '                 bot\'s own; --type is user, general, feedback or reference',
  '  remember --list [--bot <id>] [--json]',
  '                 list the facts with their ids; --json prints one document',
  '  remember --forget <entry-id> [--bot <id>]',
  '                 remove the fact whose id --list printed',
  '  channel link <channel> [--secret <name>] [--as <name>]',
  '                 print a one-time code that a chat sends back to link itself to',
  '                 you, or with --as to a roster member, which needs a tty unless',
  '                 it is you; the channel is telegram, slack, signal or whatsapp and',
  '                 --secret names the vault secret it reads, the channel name by default',
  '  channel unlink <channel>',
  '                 switch a channel off and remove its linked chats',
  '  channel roster add <name> [--role owner|member]',
  '  channel roster remove <name>',
  '  channel roster list',
  '                 the only way to write operators.json, who may answer from a chat;',
  '                 --role defaults to member and an owner add replaces the owner',
  '  channel list [--json]',
  '                 each configured channel with its linked chats, queued sends and listener,',
  '                 then one held line per chat holding a prompt and one notApprover line',
  '                 per actor a chat refused; --json prints one document',
  '  channel send <channel> <conversation> <text>',
  '                 queue one test message to a linked chat and send it now',
  '  channel drain',
  '                 send every due queued message once; exits 1 when one failed or may',
  '                 have landed, and never resends a message that may have landed',
  '  channel listen <channel>',
  '                 run one transport until stopped: telegram, slack, signal, whatsapp or terminal',
  '  channel setup <channel> [--check [--json]] [--remove] [--secret <name>] [--as <name>]',
  '                 [--tunnel quick|named|own] [--hostname <host>]',
  '                 take a channel from nothing to a linked chat: store its secrets, start its jobs',
  '                 and link this terminal\'s operator, asking a typed yes before any install;',
  '                 --check reports each step and changes nothing, --remove undoes what setup did',
  '  setup [--check [--json]] [--remove]',
  '                 set this repository up for bots in one guided run: the runtime',
  '                 dependencies, the state root, bots/config.json, a first bot from',
  '                 a recipe and the drain job, then the screen and channel offers,',
  '                 each host change after a typed yes; --check reports each step',
  '                 and changes nothing, --remove undoes what setup did',
  '  intake listen <provider> [--port <n>] [--secret <name>] [--team <id>]',
  '                 run one webhook listener on 127.0.0.1 until stopped, for clickup, github',
  '                 or linear; --port defaults to 47800 and --secret names the vault secret',
  '                 that signs each event, <provider>-webhook by default',
  '                 --team, for clickup only, polls that team on the slots of each bot\'s poll start',
  '  secret set <name> [--store keychain|file]',
  '                 store one secret in the vault, read from a prompt with echo off,',
  '                 or one piped line, and never from an argument; --store picks',
  '                 the keychain or a 0600 file, the keychain by default when the host has one',
  '  secret list    print each stored name, its store and when it was set, never a value',
  '  secret forget <name>',
  '                 remove a secret from the vault and from both stores',
  '  status [--json] [--rebuild] [--all] [--unregister <owner/name>]',
  '                 show every installed bot, its last run and delivery, and open',
  '                 needs-you items, from the status index; --rebuild rebuilds the',
  '                 index from run records, --unregister hides an identity\'s rows',
  '                 and deletes nothing, --all shows hidden identities too',
  '  activity [--json] [--explain <bot>]',
  '                 what every bot is doing, grouped: needs you, working, scheduled,',
  '                 done, stopped, failed and recurring, and --json prints one document;',
  '                 --explain prints one bot\'s rows with why each is where it is',
  '  stop <bot>     end the bot\'s run in flight: its child\'s process group is ended and',
  '                 the record says stopped-by-operator; exits 4 when nothing runs',
  '  routines [--json]',
  '                 every bot with a routine block: its start, what it does, its',
  '                 outcome, the switch it reads as and its failure streak',
  '  runs [--json]',
  '                 every run record newest first: when it was dispatched, the',
  '                 repository, bot, run, exit, duration and cost, read-only',
  '  runs show <run-id> [--json] [--all]',
  '                 what one run did: its exit, delivery, kept worktree and answer, read-only;',
  '                 a run of this repository unless --all, and refused inside a bot run',
  '  workflow check [--json]',
  '                 check the workflow files under bots/ with the definition checker,',
  '                 read-only, and print only their lines; --json prints one document',
  '  workflow approve <workflow-id> [--json]',
  '                 approve one workflow file by its sha256 under the state root, so the',
  '                 drain follows its chain until the file changes; refused inside a bot run',
  '  ui [--ascii] [--bell] [--bell-failed] [--no-mouse] [--no-motion] [--theme <system|dark|light|mono>]',
  '     [--nerd-font] [--terminal <ghostty|wezterm|kitty|terminal|here>]',
  '                 open the terminal screen; the binary is built from .skilled/skills/system-skilled-bots/runtime/bots-tui',
  '                 with cargo build --release --locked, NO_COLOR draws it without colour',
  '  ui --download   download the prebuilt macOS screen after a typed yes, install it only when its',
  '                 SHA-256 matches the release manifest and its contract matches this CLI\'s',
  '                 and --ascii draws plain ASCII glyphs',
  '                 --bell rings the terminal bell when more items wait',
  '                 --bell-failed also rings it once for each failed run',
  '                 the mouse is captured, so the wheel scrolls and a click acts as its key;',
  '                 --no-mouse leaves the mouse to the terminal (--mouse is still accepted)',
  '                 --no-motion draws no animation, as BOTS_NO_MOTION=1 does',
  '                 --theme opens in that theme, system by default; NO_COLOR still wins',
  '                 the screen draws in the current terminal, whatever it is, and --terminal here does the same;',
  '                 --nerd-font draws the icons there when its font is a Nerd Font',
  '                 --terminal ghostty, wezterm, kitty or terminal opens a new window of that terminal on macOS',
  '                 in JetBrainsMono Nerd Font with its icons; over SSH, in tmux or screen, without a TTY',
  '                 and off macOS it draws in the current terminal instead',
  '',
  'exit codes: 0 completed, 1 run failure, 2 usage, 3 recursion guard, 4 refused before dispatch, 5 awaiting decision, 6 chat message saved and waiting for a free bot',
  '',
  'approvals: a bot asks before an action in this order, and the first answer wins:',
  '  1. a kind of action: pay, credentials, delete, send, share or post',
  '  2. a rule, 3. auto-review, 4. extra vigilant',
  'rungs 2 to 4 are not implemented, because no store supplies them.',
].join('\n');

const COMMON_OPTIONS = ['repo', 'skilled-tree'];
// Options that are switches and take no value.
const FLAG_OPTIONS = new Set(['scheduled', 'rebuild', 'json', 'all', 'full-access', 'ascii', 'bell', 'bell-failed', 'mouse', 'no-mouse', 'no-motion', 'download', 'list', 'transcript', 'check', 'remove', 'reset', 'delete', 'prune', 'nerd-font']);
const SCHEDULE_ACTIONS = ['install', 'uninstall', 'preview'];
// The themes the terminal screen's --theme takes, mirroring ThemeName::parse in the crate.
const UI_THEMES = ['system', 'dark', 'light', 'mono'];
// The values --terminal takes, mirroring TERMINAL_CHOICES in the runtime's ui-window module. The list
// is repeated here because these refusals run before the runtime loads.
const UI_TERMINALS = ['ghostty', 'wezterm', 'kitty', 'terminal', 'here'];
const SKILL_ACTIONS = ['propose'];
// The name grammar a skill folder must match, mirroring SKILL_NAME_PATTERN in the runtime's skills
// module. The pattern is repeated here because these refusals run before the runtime loads.
const SKILL_NAME_PATTERN = /^[a-z0-9][a-z0-9-]*$/;
const ENQUEUE_OPTIONS = ['source', 'event-id', 'key', 'prompt', 'origin', 'fired-slot', 'git-commit'];
const STATUS_OPTIONS = ['rebuild', 'json', 'all', 'unregister'];
// The reads --with may name, in the order the screen draws them.
const WITH_NAMES = ['status', 'activity', 'routines'];
const REMEMBER_OPTIONS = ['bot', 'type', 'as', 'list', 'json', 'forget'];
// The transports a channel verb can name, mirroring CONFIGURED_CHANNELS in the runtime's channel
// module. The list is repeated here because these refusals run before the runtime loads.
const CHANNEL_NAMES = ['telegram', 'slack', 'signal', 'whatsapp'];
// The channels bots channel listen can run, mirroring the keys of LISTEN_TRANSPORTS below. The
// list is repeated here because these refusals run before the runtime loads.
const LISTEN_CHANNELS = ['telegram', 'slack', 'signal', 'whatsapp', 'terminal'];
// The providers bots intake listen can serve, mirroring INTAKE_PROVIDERS in the runtime's event
// adapters module. The list is repeated here because these refusals run before the runtime loads.
const INTAKE_PROVIDERS = ['clickup', 'github', 'linear'];
// The port the intake binds when the operator names none, mirroring DEFAULT_INTAKE_PORT in the
// runtime's event intake module. The number is repeated here for the same reason.
const DEFAULT_INTAKE_PORT = 47800;
// The lowest port an installed intake may bind, mirroring INTAKE_PORT_MIN in the runtime's
// installer, repeated because this refusal runs before the runtime loads.
const INTAKE_PORT_MIN = 1024;
// The line each empty read prints under its empty line, so an empty list says what would fill it.
// The routines and inbox lines copy the screen's own empty-pane copy.
const EMPTY_TEACHING = Object.freeze({
  routines: 'A routine is the four-part block in a BOT.md: what it does, when it starts, whether it acts or tells, and when it is done.',
  inbox: 'A bot that needs an answer appears here.',
  status: 'A bot appears here once it has run or its schedule is installed.',
  runs: 'A run appears here once a bot has run.',
  channels: 'A channel appears here once a chat is linked with bots channel link <channel>.',
  grants: 'A grant appears here once you answer a question with --scope always --expires <hours>.',
  roster: 'A name appears here once you add it with bots channel roster add <name> --role owner.',
});
const ROSTER_ROLES = ['owner', 'member'];
// The name grammar a stored secret must match, mirroring SECRET_NAME_PATTERN in the runtime's
// secrets module. The pattern is repeated here because these refusals run before the runtime loads.
const SECRET_NAME_PATTERN = /^[a-z0-9][a-z0-9-]*$/;
const SECRET_NAME_MAX = 64;
// The stores a set may name, mirroring SecretBackend in the runtime's secrets module.
const SECRET_STORES = ['keychain', 'file'];
// The longest value a set accepts, counted in code points. The longest piped line it reads before
// refusing. Both mirror the bounds the runtime's secrets module refuses at.
const SECRET_VALUE_MAX_CODE_POINTS = 16_384;
const SECRET_PIPE_MAX_BYTES = 65_536;
// The set refusals that mean the request itself was written wrong, as opposed to a store that broke.
const SECRET_USAGE_REASONS = new Set(['secret-name-invalid', 'secret-empty', 'secret-too-long', 'secret-keychain-unavailable']);
// How many positional arguments each verb takes, and the options it accepts beyond the common ones.
const VERB_SPECS = {
  run: { ids: 1, options: ['schedule-index', 'as'] },
  disable: { ids: 1, options: [] },
  enable: { ids: 1, options: [] },
  pause: { ids: 1, options: [] },
  resume: { ids: 1, options: [] },
  inbox: { ids: 0, options: ['json', 'all', 'with'] },
  enqueue: { ids: 1, options: ENQUEUE_OPTIONS },
  drain: { ids: 0, options: ['scheduled'] },
  answer: { ids: 2, options: ['as', 'scope', 'expires'] },
  grants: { ids: 2, options: ['json'] },
  chat: { ids: 1, options: ['message', 'transcript', 'list', 'conversation', 'json', 'reset', 'delete', 'prune', 'older-than', 'search', 'rename'] },
  remember: { ids: 1, options: REMEMBER_OPTIONS },
  channel: { ids: 0, options: ['role', 'secret', 'as', 'json', 'check', 'remove', 'tunnel', 'hostname'] },
  intake: { ids: 2, options: ['port', 'secret', 'team'] },
  secret: { ids: 0, options: ['store'] },
  skill: { ids: 2, options: ['name'] },
  schedule: { ids: 2, options: ['full-access', 'port', 'team'] },
  status: { ids: 0, options: STATUS_OPTIONS },
  activity: { ids: 0, options: ['json', 'explain'] },
  stop: { ids: 1, options: [] },
  routines: { ids: 0, options: ['json'] },
  runs: { ids: 2, options: ['json', 'all'] },
  workflow: { ids: 1, options: ['json'] },
  ui: { ids: 0, options: ['ascii', 'bell', 'bell-failed', 'mouse', 'no-mouse', 'no-motion', 'theme', 'download', 'nerd-font', 'terminal'] },
  setup: { ids: 0, options: ['check', 'remove', 'json'] },
};
// Verbs whose id is a bot, so identity and the state root come from that bot's installed job first.
const ON_ONE_BOT = new Set(['run', 'enable', 'disable', 'pause', 'resume', 'stop']);
const KNOWN_OPTIONS = new Set([...COMMON_OPTIONS, ...ENQUEUE_OPTIONS, ...STATUS_OPTIONS, 'schedule-index', 'as', 'scope', 'expires', 'bot', 'type', 'forget', 'role', 'secret', 'port', 'team', 'store', 'name', 'message', 'conversation', 'search', 'rename', 'older-than', 'tunnel', 'hostname', 'with', 'theme', 'terminal', 'explain', ...FLAG_OPTIONS]);
// The marker a bot schedule's job file sets, the renderer's SCHEDULED_FIRE_ENV. A schedule index
// moves the schedule's slot accounting, so only the installed job may pass one.
const SCHEDULED_FIRE_ENV = 'SKILLED_BOTS_SCHEDULED_FIRE';
const PINNED_IDENTITY_ENV = 'SKILLED_BOTS_IDENTITY';
const PINNED_STATE_ROOT_ENV = 'SKILLED_BOTS_STATE_ROOT';
// The names an actor may take, mirroring ACTOR_PATTERN in the runtime's actor module. The pattern
// is repeated here because these refusals run before the runtime loads.
const ACTOR_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
// The entry types a memory line may name, mirroring MEMORY_TYPES in the runtime's memory module.
// The list is repeated here because these refusals run before the runtime loads.
const MEMORY_TYPES = ['user', 'general', 'feedback', 'reference'];
// The operator pinned into a job at install time, the runtime's PINNED_OPERATOR_ENV.
const PINNED_OPERATOR_ENV = 'SKILLED_BOTS_OPERATOR';
// A scope that would grant every answer in a conversation, which this command cannot record.
const UNSUPPORTED_SCOPES = new Set(['conversation']);
// The scopes an answer may take. always records once and writes a standing grant beside it.
const ANSWER_SCOPES = new Set(['once', 'deny', 'always']);
// The actions of the grants verb.
const GRANT_ACTIONS = ['list', 'revoke'];
// Every verb whose every form writes, which a bot child may not run. A verb with a read form gets
// its own check beside the remember and secret ones, and a new verb joins this list unless it is a
// pure read.
const CHILD_REFUSED_VERBS = new Set(['answer', 'enable', 'skill', 'run', 'disable', 'pause', 'resume', 'stop', 'enqueue', 'drain', 'schedule', 'intake']);
// Free text a person types: a prompt such as "- fix the lint warnings" may start with a dash, and
// a chat message and a conversation title such as "-draft notes" are free text too. A value that is
// itself one of this CLI's flags still means the value was left out.
const FREE_TEXT_OPTIONS = new Set(['prompt', 'origin', 'key', 'message', 'search', 'rename']);
// How long bots stop waits for a run to close before it says the run is still ending. A run reads
// its stop request once a second and gives its child's group a few seconds' grace before SIGKILL.
const STOP_WAIT_MS = 20_000;
// A terminal wraps a pasted block in these two sequences once bracketed paste is on, so the chat
// loop can tell a paste from a person pressing Enter on each line.
const PASTE_START = '\x1b[200~';
const PASTE_END = '\x1b[201~';

// ─────────────────────────────────────────────────────────────────────────────
// 3. ARGUMENT PARSING & CALLER CHECKS
// ─────────────────────────────────────────────────────────────────────────────

function missingValue(name, value) {
  if (value === undefined) return true;
  if (!value.startsWith('-')) return false;
  if (!FREE_TEXT_OPTIONS.has(name)) return true;
  return value === '--' || value === '-h' || value === '--help' || (value.startsWith('--') && KNOWN_OPTIONS.has(value.slice(2)));
}

function usageExit(message, stream = process.stderr) {
  if (message) stream.write(`bots: ${message}\n`);
  stream.write(`${USAGE}\n`);
  return 2;
}

// The OS user's name, or null when the lookup fails, so a name that cannot be read never matches.
function osUser() {
  try {
    return require('node:os').userInfo().username;
  } catch {
    return null;
  }
}

// Whether this process is a bot's own child, which the dispatcher marks with a run id and a
// dispatched session marks with the child flag. A child runs as the same OS user as the operator,
// so the marker is the only thing that tells them apart. It is a bar against the ordinary case and
// not an authentication: a child that clears the marker is not stopped by it.
function isBotChild(env) {
  const runId = env.SKILLED_BOT_RUN_ID;
  if (typeof runId === 'string' && runId !== '') return true;
  return env.AI_SESSION_CHILD === '1';
}

// The refusals that keep a script from claiming another person's name. They run here, before the
// runtime loads, so no caller reaches the answer or the run with a borrowed name.
function checkActorOptions(parsed) {
  const { options } = parsed;
  const isAnswer = parsed.verb === 'answer';
  const given = options.as !== undefined;
  const actor = given ? options.as.trim() : '';
  if (given && actor === '') return { message: 'option --as needs a value' };
  if (given && !ACTOR_PATTERN.test(actor)) return { message: '--as takes a name' };
  if (isAnswer && options.scope !== undefined) {
    // The refusal stays a parse refusal at exit 2, and its detail says why a conversation-wide allow cannot be recorded.
    if (UNSUPPORTED_SCOPES.has(options.scope)) return { message: 'grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always' };
    if (!ANSWER_SCOPES.has(options.scope)) return { message: '--scope takes once, deny or always' };
  }
  // Only a standing grant has a length, so an expiry beside any other scope means the scope was left out.
  if (isAnswer && options.expires !== undefined && options.scope !== 'always') return { message: '--expires needs --scope always' };
  const me = osUser();
  const tty = process.stdin.isTTY === true;
  if (given && !(me !== null && actor === me.trim()) && !tty) return { message: '--as needs a tty' };
  if (isAnswer && !given) {
    const pinned = process.env[PINNED_OPERATOR_ENV];
    const name = pinned === undefined ? '' : pinned.trim();
    const mine = me !== null && name === me.trim();
    if (ACTOR_PATTERN.test(name) && process.env[SCHEDULED_FIRE_ENV] !== '1' && !mine && !tty) {
      return { message: '--as needs a tty' };
    }
  }
  return null;
}

// The refusals a remember request gets before any file is read. They run here, before the runtime
// loads, so a malformed request never reaches a memory file.
function checkRemember(parsed) {
  const { options } = parsed;
  const fact = parsed.args[0];
  const list = options.list === true;
  const forget = options.forget !== undefined;
  if (list && forget) return 'remember takes --list or --forget, not both';
  if (list && fact !== undefined) return 'remember --list takes no fact';
  if (list && options.type !== undefined) return 'remember --list takes no --type';
  if (list && options.as !== undefined) return 'remember --list takes no --as';
  if (forget && fact !== undefined) return 'remember --forget takes no fact';
  if (!list && !forget && (fact === undefined || fact.trim() === '')) return 'remember needs a fact';
  if (options.json === true && !list) return '--json needs --list';
  if (options.type !== undefined && !MEMORY_TYPES.includes(options.type)) return '--type takes user, general, feedback or reference';
  if (forget && !/^[0-9a-f]{8}$/.test(options.forget)) return '--forget takes an entry id';
  return null;
}

// The refusals a refresh request gets before any file is read. They run here, before the runtime
// loads, so a malformed request never reaches a read.
function checkWith(parsed) {
  const { options } = parsed;
  if (options.json !== true) return '--with needs --json';
  if (options.all === true) return '--with takes no --all';
  const names = options.with.split(',');
  if (names.some((name) => name === '')) return '--with needs at least one name';
  const unknown = names.find((name) => !WITH_NAMES.includes(name));
  if (unknown !== undefined) return `--with names status, activity or routines: ${unknown}`;
  const seen = new Set();
  for (const name of names) {
    if (seen.has(name)) return `--with names each part once: ${name}`;
    seen.add(name);
  }
  return null;
}

function checkEnqueue(options, ids) {
  if (options['git-commit'] !== undefined) {
    const extra = ENQUEUE_OPTIONS.find((name) => name !== 'git-commit' && options[name] !== undefined);
    if (extra) return `--git-commit takes no --${extra}`;
    if (ids.length > 0) return 'enqueue --git-commit takes no bot id';
    return null;
  }
  if (ids.length === 0) return 'enqueue needs a bot id';
  if (ids.length > 1) return `unexpected argument: ${ids[1]}`;
  if (options.source === undefined) return 'enqueue needs --source';
  // Only their own producers write these three sources, so an operator's request cannot pose as a
  // workflow step, a resume or a commit.
  if (options.source === 'chain') return 'enqueue --source chain is written only by the drain';
  if (options.source === 'answer') return 'enqueue --source answer is written only by bots answer';
  if (options.source === 'git-commit') return 'enqueue --source git-commit is written only by bots enqueue --git-commit';
  if (options['event-id'] === undefined && options.key === undefined) return 'enqueue needs --event-id or --key';
  // The key would win silently, so the event id the operator named would not be the dedupe id.
  if (options['event-id'] !== undefined && options.key !== undefined) return 'enqueue takes --event-id or --key, not both';
  return null;
}

// The refusals a chat request gets before any file is read. They run here, before the runtime
// loads, so a malformed chat request never reaches a conversation file.
function checkChat(ids, options) {
  if (ids.length === 0) return 'chat needs a bot id';
  if (ids.length > 1) return `unexpected argument: ${ids[1]}`;
  // A search or a remove is a call of its own, so a mistyped call never both sends and removes.
  const own = ['reset', 'delete', 'prune', 'search', 'rename'].filter((name) => options[name] !== undefined);
  const sends = ['message', 'transcript', 'list'].filter((name) => options[name] !== undefined);
  if (own.length > 1 || (own.length === 1 && sends.length > 0)) {
    return `chat takes one of ${[...own, ...sends].map((name) => `--${name}`).join(', ')}, not several`;
  }
  // A prune removes files, so a day count that is missing or not a whole number of days 1 or more
  // stops the call before anything is read.
  if (options['older-than'] !== undefined && options.prune !== true) return '--older-than needs --prune';
  if (options.prune === true) {
    if (options['older-than'] === undefined) return 'chat --prune needs --older-than <days>';
    if (!/^[1-9][0-9]{0,5}$/.test(options['older-than'])) return '--older-than takes a whole number of days, 1 or more';
    if (options.conversation !== undefined) return 'chat --prune takes no --conversation';
  }
  if (options.rename !== undefined && options.rename.trim() === '') return 'chat --rename needs a title';
  if (options.search !== undefined) {
    if (options.search.trim() === '') return 'chat --search needs some text';
    if (options.conversation !== undefined) return 'chat --search takes no --conversation';
  }
  // A list names no conversation and sends nothing, so the options that would do either are refused
  // rather than quietly ignored.
  if (options.list === true) {
    if (options.message !== undefined || options.transcript === true) return 'chat --list takes no --message or --transcript';
    if (options.conversation !== undefined) return 'chat --list takes no --conversation';
  }
  if (options.message !== undefined && options.transcript === true) return 'chat takes --message or --transcript, not both';
  if (options.json === true && options.transcript !== true && options.list !== true && options.search === undefined) return '--json needs --transcript, --list or --search';
  if (options.message !== undefined && options.message !== '-' && options.message.trim() === '') return 'chat needs a message';
  return null;
}

// --message - reads the draft from stdin, so a pasted token never sits in a process table. One
// trailing line feed is the end of the line and not part of the message.
function readStdinText() {
  const text = require('node:fs').readFileSync(0, 'utf8');
  return text.replace(/\r?\n$/, '');
}

// The channel group takes a subverb and its operands, so its argv is checked here rather than by
// the id count every other verb uses.
function parseChannel(verb, ids, options) {
  const [sub, ...rest] = ids;
  if (!sub) return { error: 'channel needs link, unlink, roster, list, send, drain, listen or setup' };
  // setup reads --json itself, so the refusal every other sub gets must not take it first.
  if (options.json !== undefined && sub !== 'list' && sub !== 'setup') return { error: `channel ${sub} takes no --json` };
  // These options describe setup's own steps, so no other sub reads them as its own.
  const setupOnly = ['check', 'remove', 'tunnel', 'hostname'].find((name) => options[name] !== undefined);
  if (setupOnly !== undefined && sub !== 'setup') return { error: `channel ${sub} takes no --${setupOnly}` };
  // A name the vault refuses would only fail at the store, after the operator typed the value.
  if (options.secret !== undefined && (!SECRET_NAME_PATTERN.test(options.secret) || options.secret.length > SECRET_NAME_MAX)) {
    return { error: '--secret takes a secret name' };
  }
  if (sub === 'link' || sub === 'unlink') {
    if (rest.length === 0) return { error: `channel ${sub} needs a channel: ${CHANNEL_NAMES.join(', ')}` };
    if (rest.length > 1) return { error: `unexpected argument: ${rest[1]}` };
    if (!CHANNEL_NAMES.includes(rest[0])) return { error: `channel ${sub} takes ${CHANNEL_NAMES.join(', ')}` };
    if (options.role !== undefined) return { error: `channel ${sub} takes no --role` };
    if (sub === 'unlink' && options.secret !== undefined) return { error: 'channel unlink takes no --secret' };
    if (sub === 'unlink' && options.as !== undefined) return { error: 'channel unlink takes no --as' };
    return { verb, id: undefined, args: [sub, rest[0]], options };
  }
  if (sub === 'roster') {
    const [action, ...names] = rest;
    if (!action) return { error: 'channel roster needs add, remove or list' };
    if (!['add', 'remove', 'list'].includes(action)) return { error: `unknown channel roster verb: ${action}` };
    if (options.secret !== undefined) return { error: 'channel roster takes no --secret' };
    if (options.as !== undefined) return { error: 'channel roster takes no --as' };
    if (action !== 'add' && options.role !== undefined) return { error: `channel roster ${action} takes no --role` };
    if (action === 'list') {
      if (names.length > 0) return { error: `unexpected argument: ${names[0]}` };
      return { verb, id: undefined, args: ['roster', 'list'], options };
    }
    if (names.length === 0) return { error: `channel roster ${action} needs a name` };
    if (names.length > 1) return { error: `unexpected argument: ${names[1]}` };
    const name = names[0].trim();
    if (!ACTOR_PATTERN.test(name)) return { error: 'channel roster takes a name' };
    if (options.role !== undefined && !ROSTER_ROLES.includes(options.role)) return { error: '--role takes owner or member' };
    return { verb, id: undefined, args: ['roster', action, name], options };
  }
  if (sub === 'list') {
    if (rest.length > 0) return { error: `unexpected argument: ${rest[0]}` };
    const given = ['role', 'secret', 'as'].find((name) => options[name] !== undefined);
    if (given) return { error: `channel list takes no --${given}` };
    return { verb, id: undefined, args: ['list'], options };
  }
  if (sub === 'send') {
    const given = ['role', 'secret', 'as'].find((name) => options[name] !== undefined);
    if (given) return { error: `channel send takes no --${given}` };
    if (rest.length < 3 || rest[1].trim() === '') return { error: 'channel send needs a channel, a conversation and the text' };
    if (rest.length > 3) return { error: `unexpected argument: ${rest[3]}` };
    if (!CHANNEL_NAMES.includes(rest[0])) return { error: `channel send takes ${CHANNEL_NAMES.join(', ')}` };
    if (rest[2].trim() === '') return { error: 'channel send needs the text' };
    return { verb, id: undefined, args: ['send', rest[0], rest[1].trim(), rest[2]], options };
  }
  if (sub === 'drain') {
    if (rest.length > 0) return { error: `unexpected argument: ${rest[0]}` };
    const given = ['role', 'secret', 'as'].find((name) => options[name] !== undefined);
    if (given) return { error: `channel drain takes no --${given}` };
    return { verb, id: undefined, args: ['drain'], options };
  }
  if (sub === 'listen') {
    if (rest.length === 0) return { error: `channel listen needs a channel: ${LISTEN_CHANNELS.join(', ')}` };
    if (rest.length > 1) return { error: `unexpected argument: ${rest[1]}` };
    if (!LISTEN_CHANNELS.includes(rest[0])) return { error: `channel listen takes ${LISTEN_CHANNELS.join(', ')}` };
    const given = ['role', 'secret', 'as'].find((name) => options[name] !== undefined);
    if (given) return { error: `channel listen takes no --${given}` };
    return { verb, id: undefined, args: ['listen', rest[0]], options };
  }
  if (sub === 'setup') {
    if (rest.length === 0) return { error: `channel setup needs a channel: ${CHANNEL_NAMES.join(', ')}` };
    if (!CHANNEL_NAMES.includes(rest[0])) return { error: `channel setup takes ${CHANNEL_NAMES.join(', ')}` };
    if (rest.length > 1) return { error: `unexpected argument: ${rest[1]}` };
    if (options.role !== undefined) return { error: 'channel setup takes no --role' };
    if (options.check === true && options.remove === true) return { error: 'channel setup takes --check or --remove, not both' };
    if (options.json === true && options.check !== true) return { error: 'channel setup takes --json only with --check' };
    if (options.remove === true) {
      const given = ['secret', 'tunnel', 'hostname', 'as'].find((name) => options[name] !== undefined);
      if (given !== undefined) return { error: `channel setup --remove takes no --${given}` };
    }
    if (options.tunnel !== undefined && !['quick', 'named', 'own'].includes(options.tunnel)) return { error: '--tunnel takes quick, named or own' };
    // A tunnel and its hostname describe WhatsApp's own connection, so only that channel takes them.
    const own = ['tunnel', 'hostname'].find((name) => options[name] !== undefined);
    if (own !== undefined && rest[0] !== 'whatsapp') return { error: `channel setup ${rest[0]} takes no --${own}` };
    return { verb, id: undefined, args: ['setup', rest[0]], options };
  }
  return { error: `unknown channel verb: ${sub}` };
}

// The secret group takes a subverb and its operands, so its argv is checked here rather than by the
// id count every other verb uses. The name grammar is checked later, beside the store, so a name
// that fails it is refused with the reason the store itself would give.
function parseSecret(verb, ids, options) {
  const [sub, ...rest] = ids;
  if (!sub) return { error: 'secret needs set, list or forget' };
  if (!['set', 'list', 'forget'].includes(sub)) return { error: `unknown secret verb: ${sub}` };
  if (sub === 'list') {
    if (rest.length > 0) return { error: `unexpected argument: ${rest[0]}` };
    if (options.store !== undefined) return { error: 'secret list takes no --store' };
    return { verb, id: undefined, args: ['list'], options };
  }
  if (sub === 'forget' && options.store !== undefined) return { error: 'secret forget takes no --store' };
  if (rest.length === 0) return { error: `secret ${sub} needs a name` };
  if (rest.length > 1) return { error: `unexpected argument: ${rest[1]}` };
  if (sub === 'set' && options.store !== undefined && !SECRET_STORES.includes(options.store)) {
    return { error: '--store takes keychain or file' };
  }
  return { verb, id: undefined, args: [sub, rest[0]], options };
}

/**
 * Parse the arguments into one verb, its ids and its options, refusing an unknown or misplaced option.
 *
 * @param {string[]} argv - The arguments after the script name
 * @returns {Object} `{ help: true }`, `{ error }` naming the first problem, or `{ verb, id, args, options }`
 */
function parseArgs(argv) {
  const options = {};
  const positional = [];
  let optionsDone = false;
  for (let i = 0; i < argv.length; i += 1) {
    const token = argv[i];
    if (!optionsDone && token === '--') {
      optionsDone = true;
      continue;
    }
    if (!optionsDone && (token === '--help' || token === '-h')) {
      // Help for a verb that does not exist would hide the typo, so the verb is checked first.
      const named = positional[0];
      if (named !== undefined && !VERB_SPECS[named]) return { error: `unknown verb: ${named}` };
      return { help: true };
    }
    if (!optionsDone && token.startsWith('-')) {
      const name = token.startsWith('--') ? token.slice(2) : '';
      if (!KNOWN_OPTIONS.has(name)) return { error: `unknown option: ${token}` };
      if (FLAG_OPTIONS.has(name)) {
        options[name] = true;
        continue;
      }
      const value = argv[i + 1];
      if (missingValue(name, value)) return { error: `option ${token} needs a value` };
      options[name] = value;
      i += 1;
      continue;
    }
    positional.push(token);
  }
  const [verb, ...ids] = positional;
  if (!verb) return { error: 'no verb given' };
  const spec = VERB_SPECS[verb];
  if (!spec) return { error: `unknown verb: ${verb}` };
  const misplaced = Object.keys(options).find((name) => !COMMON_OPTIONS.includes(name) && !spec.options.includes(name));
  if (misplaced) return { error: `${verb} takes no --${misplaced}` };
  if (options.theme !== undefined && !UI_THEMES.includes(options.theme)) {
    return { error: `--theme takes ${UI_THEMES.join(', ')}` };
  }
  if (options.terminal !== undefined && !UI_TERMINALS.includes(options.terminal)) {
    return { error: `--terminal takes ${UI_TERMINALS.join(', ')}` };
  }
  if (verb === 'enqueue') {
    const problem = checkEnqueue(options, ids);
    if (problem) return { error: problem };
    return { verb, id: ids[0], args: ids.slice(1), options };
  }
  if (verb === 'chat') {
    const problem = checkChat(ids, options);
    if (problem) return { error: problem };
    return { verb, id: ids[0], args: [], options };
  }
  if (verb === 'schedule') {
    if (ids.length === 0 || !SCHEDULE_ACTIONS.includes(ids[0])) return { error: `schedule needs ${SCHEDULE_ACTIONS.join(' or ')}` };
    if (!ids[1]) return { error: `schedule ${ids[0]} needs a bot id, or drain` };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    if (ids[0] === 'preview' && options['full-access'] === true) return { error: 'schedule preview takes no --full-access' };
    if (options.port !== undefined && (ids[0] !== 'install' || !ids[1].startsWith('intake:'))) return { error: 'intake-port-invalid: --port is taken only by schedule install intake:<provider>' };
    if (options.port !== undefined && (!/^[1-9]\d{3,4}$/.test(options.port) || Number(options.port) < INTAKE_PORT_MIN || Number(options.port) > 65535)) return { error: 'intake-port-invalid: --port takes a whole number from 1024 to 65535' };
    if (options.team !== undefined && (ids[0] !== 'install' || ids[1] !== 'intake:clickup')) return { error: 'intake-poll-team-invalid: --team is taken only by schedule install intake:clickup' };
    if (options.team !== undefined && !/^[0-9]{1,20}$/.test(options.team)) return { error: 'intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits' };
    return { verb, id: ids[1], args: [ids[0]], options };
  }
  if (verb === 'skill') {
    if (ids.length === 0) return { error: `skill needs ${SKILL_ACTIONS.join(' or ')}` };
    if (!SKILL_ACTIONS.includes(ids[0])) return { error: `unknown action: ${ids[0]}` };
    if (!ids[1]) return { error: `skill ${ids[0]} needs a run id` };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    if (options.name !== undefined && !SKILL_NAME_PATTERN.test(options.name)) return { error: '--name takes a skill name' };
    return { verb, id: ids[1], args: [ids[0]], options };
  }
  if (options['schedule-index'] !== undefined && !/^(?:0|[1-9]\d*)$/.test(options['schedule-index'])) {
    return { error: '--schedule-index takes a whole number' };
  }
  if (verb === 'grants') {
    if (ids.length === 0 || !GRANT_ACTIONS.includes(ids[0])) return { error: `grants needs ${GRANT_ACTIONS.join(' or ')}` };
    if (ids[0] === 'list') {
      if (ids.length > 1) return { error: `unexpected argument: ${ids[1]}` };
      return { verb, id: undefined, args: ['list'], options };
    }
    if (options.json === true) return { error: 'grants revoke takes no --json' };
    if (!ids[1]) return { error: 'grants revoke needs a grant id' };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    return { verb, id: ids[1], args: ['revoke'], options };
  }
  if (verb === 'answer') {
    if (ids.length === 0) return { error: 'answer needs an item id and the answer text' };
    if (ids.length === 1 || ids[1].trim() === '') return { error: 'answer needs the answer text' };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    return { verb, id: ids[0], args: [ids[1]], options };
  }
  if (verb === 'intake') {
    if (ids[0] !== 'listen') return { error: 'intake needs listen' };
    if (!ids[1]) return { error: `intake listen needs a provider: ${INTAKE_PROVIDERS.join(', ')}` };
    if (!INTAKE_PROVIDERS.includes(ids[1])) return { error: `intake listen takes ${INTAKE_PROVIDERS.join(', ')}` };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    if (options.port !== undefined && (!/^[1-9]\d{0,4}$/.test(options.port) || Number(options.port) > 65535)) {
      return { error: '--port takes a port from 1 to 65535' };
    }
    if (options.secret !== undefined && (!SECRET_NAME_PATTERN.test(options.secret) || options.secret.length > SECRET_NAME_MAX)) {
      return { error: '--secret takes a secret name' };
    }
    if (options.team !== undefined && ids[1] !== 'clickup') return { error: 'intake-poll-team-invalid: --team is taken only by intake listen clickup' };
    if (options.team !== undefined && !/^[0-9]{1,20}$/.test(options.team)) return { error: 'intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits' };
    return { verb, id: undefined, args: ['listen', ids[1]], options };
  }
  if (verb === 'setup') {
    if (ids.length > 0) return { error: `unexpected argument: ${ids[0]}` };
    if (options.check === true && options.remove === true) return { error: 'setup takes --check or --remove, not both' };
    if (options.json === true && options.check !== true) return { error: 'setup takes --json only with --check' };
    return { verb, id: undefined, args: [], options };
  }
  if (verb === 'channel') return parseChannel(verb, ids, options);
  if (verb === 'secret') return parseSecret(verb, ids, options);
  if (verb === 'workflow') {
    if (ids[0] === 'approve') {
      if (ids[1] === undefined) return { error: 'workflow approve needs a workflow id' };
      if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
      return { verb, id: undefined, args: ['approve', ids[1]], options };
    }
    if (ids[0] !== 'check') return { error: 'workflow needs check or approve' };
    if (ids.length > 1) return { error: `unexpected argument: ${ids[1]}` };
    return { verb, id: undefined, args: ['check'], options };
  }
  if (verb === 'runs') {
    if (ids.length === 0) return { verb, id: undefined, args: [], options };
    if (ids[0] !== 'show') return { error: `unexpected argument: ${ids[0]}` };
    if (!ids[1]) return { error: 'runs show needs a run id' };
    if (ids.length > 2) return { error: `unexpected argument: ${ids[2]}` };
    return { verb, id: ids[1], args: ['show'], options };
  }
  if (verb === 'remember') {
    if (ids.length > 1) return { error: `unexpected argument: ${ids[1]}` };
    return { verb, id: undefined, args: ids.slice(0, 1), options };
  }
  if (spec.ids === 1 && !ids[0]) return { error: `${verb} needs a bot id` };
  if (spec.ids === 0 && ids.length > 0) return { error: `${verb} takes no id` };
  if (ids.length > spec.ids) return { error: `unexpected argument: ${ids[spec.ids]}` };
  return { verb, id: ids[0], args: [], options };
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. RUNTIME LOADING
// ─────────────────────────────────────────────────────────────────────────────

function checkoutRootFrom(repoOption) {
  const start = path.resolve(repoOption || process.cwd());
  const top = spawnSync('git', ['-C', start, 'rev-parse', '--show-toplevel'], { encoding: 'utf8' });
  return top.status === 0 ? top.stdout.trim() : start;
}

// The flag wins, then the repository's configured key, then the default. A config this cannot read
// falls back to the default here, because the verb that needs a good config refuses a bad one itself.
function skilledTreeFor(rt, parsed, checkoutRoot) {
  const flag = typeof parsed.options['skilled-tree'] === 'string' ? parsed.options['skilled-tree'] : undefined;
  const config = rt.repoConfig.readRepoConfig(checkoutRoot);
  const configured = config.ok && typeof config.value.skilledTree === 'string' ? path.resolve(checkoutRoot, config.value.skilledTree) : undefined;
  return rt.installer.resolveSkilledTree({ flag, configured, fallback: DEFAULT_SKILLED_TREE }).path;
}

function runtimeModule(name) {
  return import(pathToFileURL(path.join(RUNTIME, 'lib', `${name}.ts`)).href);
}

// A global loader, not a namespaced import: the runtime requires the deep-loop
// CommonJS scripts, which a namespaced loader cannot resolve. It registers once per process,
// because every registration stacks another hook on each later import.
let loaderRegistered = false;
function registerLoader() {
  if (loaderRegistered) return;
  const { register } = require(require.resolve('tsx/esm/api', { paths: [RUNTIME] }));
  register();
  loaderRegistered = true;
}

async function loadRuntimeOnce() {
  registerLoader();
  const load = runtimeModule;
  const [runner, switches, needsYou, queue, drain, answer, installer, memory, actor, dispatch, repoConfig, stateRoot, identity, secrets, skillProposal, conversation] = await Promise.all([
    load('runner'),
    load('switches'),
    load('needs-you'),
    load('request-queue'),
    load('request-drain'),
    load('answer'),
    load('installer'),
    load('memory'),
    load('actor'),
    load('dispatch'),
    load('repo-config'),
    load('state-root'),
    load('identity'),
    load('secrets'),
    load('skill-proposal'),
    load('conversation'),
  ]);
  return { runner, switches, needsYou, queue, drain, answer, installer, memory, actor, dispatch, repoConfig, stateRoot, identity, secrets, skillProposal, conversation };
}

// One process registers the TypeScript loader once, however many verbs it runs.
let runtimeLoad = null;
function loadRuntime() {
  if (runtimeLoad === null) runtimeLoad = loadRuntimeOnce();
  return runtimeLoad;
}

// The verbs that only read a state root. Each names the extra module it needs beyond the context,
// the repository config and the installer, so a read never loads the runner, its dispatch or its
// delivery.
const LIGHT_VERBS = new Map([
  ['status', []],
  ['activity', []],
  ['runs', []],
  ['routines', []],
  ['inbox', [['needsYou', 'needs-you']]],
]);

// The same shape loadRuntime answers, filled from the modules a read verb uses. `runner` is the
// context module, which holds the exit codes, the refusal causes and the context resolver.
async function loadLight(names) {
  registerLoader();
  const [runner, repoConfig, installer] = await Promise.all([runtimeModule('run-context'), runtimeModule('repo-config'), runtimeModule('installer')]);
  const extra = await Promise.all(names.map(([, module]) => runtimeModule(module)));
  const rt = { runner, repoConfig, installer };
  names.forEach(([key], index) => {
    rt[key] = extra[index];
  });
  return rt;
}

// The payload contract the screen binary must speak. It is read from the runtime
// module rather than repeated here, so the verb and the binary cannot drift apart
// on a number this file would have to remember.
async function readPayloadContract() {
  registerLoader();
  const contract = await runtimeModule('contract');
  return contract.PAYLOAD_CONTRACT;
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. QUEUE, ANSWER & SKILL VERBS
// ─────────────────────────────────────────────────────────────────────────────

// Refusals that mean the request itself was written wrong, as opposed to a repository that cannot enqueue.
const REQUEST_SHAPE_REASONS = new Set([
  'event-id-missing',
  'source-invalid',
  'workflow-id-invalid',
  'request-field-invalid',
  'request-kind-invalid',
]);

function describeRefusal(result) {
  const detail = result.detail ? `: ${result.detail}` : '';
  if (result.reason === 'identity-unknown') {
    return `bots: identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote`;
  }
  if (result.reason === 'run-folder-refused' && result.detail === 'skilled-tree-is-worktree') {
    return 'bots: run-folder-refused: the Skilled tree is a linked worktree; pass --skilled-tree <primary checkout> or set "skilledTree" in bots/config.json';
  }
  return `bots: ${result.reason}${detail}`;
}

// Under --json a refusal is one object on stderr and no prose line, so a script reads the reason the
// prose line names. The class comes from the runner's refusal taxonomy, and a reason it does not hold has none.
function refusalObject(rt, result) {
  const causes = rt.runner.REFUSAL_CAUSES;
  const cause = Object.prototype.hasOwnProperty.call(causes, result.reason) ? causes[result.reason] : null;
  return { version: 1, reason: result.reason, class: cause === null ? null : cause.class, detail: result.detail ?? null };
}

function writeRefusal(stream, rt, result, json, prose = describeRefusal(result)) {
  stream.write(`${json ? JSON.stringify(refusalObject(rt, result)) : prose}\n`);
}

function printEnqueued(prefix, result) {
  const { status, requestId } = result.value;
  process.stdout.write(`bots: ${prefix}${status === 'duplicate' ? 'duplicate' : 'enqueued'} ${requestId}\n`);
}

function enqueueVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  if (options['git-commit'] !== undefined) {
    const result = rt.queue.enqueueCommit(checkoutRoot, options['git-commit'], resolveEnv);
    if (!result.ok) {
      process.stderr.write(`${describeRefusal(result)}\n`);
      return rt.runner.EXIT_CODES.refused;
    }
    let refused = false;
    for (const { botId, result: one } of result.value) {
      if (one.ok) {
        printEnqueued(`${botId} `, one);
      } else {
        refused = true;
        process.stderr.write(`${describeRefusal(one)} (${botId})\n`);
      }
    }
    return refused ? rt.runner.EXIT_CODES.refused : 0;
  }
  const result = rt.queue.enqueueFromCheckout(checkoutRoot, {
    kind: 'run',
    workflowId: parsed.id,
    source: options.source,
    eventId: options['event-id'] ?? null,
    key: options.key ?? null,
    prompt: options.prompt ?? '',
    origin: options.origin ?? null,
    firedSlot: options['fired-slot'] ?? null,
  }, resolveEnv);
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return REQUEST_SHAPE_REASONS.has(result.reason) ? 2 : rt.runner.EXIT_CODES.refused;
  }
  printEnqueued('', result);
  return 0;
}

async function drainVerb(rt, checkoutRoot, skilledTree, scheduled, resolveEnv) {
  let result;
  if (scheduled) {
    // The scheduled pass builds the job's environment itself.
    const outcome = await rt.installer.scheduledDrain({ checkoutRoot, skilledTree, env: process.env });
    if (outcome.kind === 'backing-off') {
      process.stderr.write(`bots: drain backing off until ${outcome.until} after: ${outcome.reason}\n`);
      return 0;
    }
    if (outcome.kind === 'refused' && outcome.backoffUntil !== null) {
      process.stderr.write(`bots: drain backs off until ${outcome.backoffUntil}\n`);
    }
    result = outcome.kind === 'drained'
      ? { ok: true, value: outcome.report }
      : { ok: false, reason: outcome.reason, ...(outcome.detail !== null ? { detail: outcome.detail } : {}) };
  } else {
    // An empty pass would load the runner and the job environment only to report nothing.
    const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
    if (context.ok) {
      const folders = rt.queue.queueFolders(context.value.stateRoot, context.value.identity);
      if (rt.queue.listClaimed(folders).length === 0 && rt.queue.listInbox(folders).length === 0) return 0;
    }
    result = await (rt.drain ?? await runtimeModule('request-drain')).drainQueue({ checkoutRoot, skilledTree, env: process.env, resolveEnv });
  }
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return result.reason === 'drain-stopped' ? rt.runner.EXIT_CODES.runFailure : rt.runner.EXIT_CODES.refused;
  }
  const { lines, claimedAtStart, remaining } = result.value;
  for (const name of claimedAtStart) {
    process.stderr.write(`bots: ${name} was already claimed when this pass began; it is not redispatched\n`);
  }
  if (lines.length > 0) {
    // A light load leaves the drain module out, so the line formatter is resolved only when a line prints.
    const drain = rt.drain ?? await runtimeModule('request-drain');
    for (const line of lines) process.stdout.write(`${drain.formatDrainLine(line)}\n`);
  }
  if (remaining > 0) {
    process.stderr.write(`bots: ${remaining} request(s) remain in the watched folder for the next pass\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  return 0;
}

function answerVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const result = rt.answer.answerItem({
    checkoutRoot,
    skilledTree,
    itemId: parsed.id,
    text: parsed.args[0],
    env: process.env,
    resolveEnv,
    surface: 'terminal',
    actor: parsed.options.as === undefined ? undefined : parsed.options.as.trim(),
    scheduled: process.env[SCHEDULED_FIRE_ENV] === '1',
    scope: parsed.options.scope,
    // A value that is not a whole number reaches the runtime as one, so the runtime refuses it grant-expiry-required.
    ...(parsed.options.expires === undefined ? {} : { expires: /^[0-9]+$/.test(parsed.options.expires) ? Number(parsed.options.expires) : Number.NaN }),
  });
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const { status, requestId, itemId } = result.value;
  const grant = result.value.grant;
  if (grant !== undefined) process.stdout.write(`bots: grant ${grant.grantId} lets ${grant.botId} ${grant.kind} without asking until ${grant.expiresAt}\n`);
  // A review item settles in place and queues no resume, so it reports the kind that settled it.
  if (status === 'reviewed') {
    process.stdout.write(`bots: item ${itemId} answered; ${result.value.kind ?? 'decision'} review recorded\n`);
    // A confirmed skill proposal lands as a skill, so the line names the file the loader now reads.
    const skill = result.value.installedSkill;
    if (skill !== undefined) process.stdout.write(`bots: skill ${skill.name} ${skill.status} at ${skill.path}\n`);
    return 0;
  }
  const sent = status === 'duplicate' ? 'duplicate: already queued' : 'enqueued';
  process.stdout.write(`bots: item ${itemId} answered; resume request ${requestId} ${sent}\n`);
  return 0;
}

// A grant lives under the state root the jobs read, so the list and the revoke resolve it as the answer does.
function grantsVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  // Under --json a refusal is the one error object on stderr, as every --json read writes it.
  const json = parsed.options.json === true;
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(process.stderr, rt, context, json);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  if (parsed.args[0] === 'revoke') {
    const revoked = rt.stateRoot.revokeStandingGrant(stateRoot, identity, parsed.id);
    if (!revoked.ok) {
      process.stderr.write(`${describeRefusal(revoked)}\n`);
      return rt.runner.EXIT_CODES.refused;
    }
    process.stdout.write(`bots: grant ${revoked.value} revoked; its bot asks again\n`);
    return 0;
  }
  const listed = rt.stateRoot.listLiveGrants(stateRoot, identity);
  if (!listed.ok) {
    writeRefusal(process.stderr, rt, listed, json);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const grants = listed.value;
  if (json) {
    const payload = grants.map((grant) => ({
      grantId: grant.grantId,
      botId: grant.botId,
      kind: grant.kind,
      grantedBy: grant.grantedBy,
      grantedAt: grant.grantedAt,
      expiresAt: grant.expiresAt,
    }));
    process.stdout.write(`${JSON.stringify({ version: 1, grants: payload }, null, 2)}\n`);
    return 0;
  }
  if (grants.length === 0) {
    process.stdout.write('bots: no live grants\n');
    process.stdout.write(`${EMPTY_TEACHING.grants}\n`);
    return 0;
  }
  for (const grant of grants) {
    process.stdout.write(`${grant.grantId}\t${grant.botId}\t${grant.kind}\tuntil ${grant.expiresAt}\tby ${grant.grantedBy}\n`);
  }
  return 0;
}

// A proposal is written under the state root the drain job reads, so the review item lands in the
// inbox the scheduled jobs see. Nothing is created before the run record reads, so a refusal writes nothing.
function skillVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    process.stderr.write(`${describeRefusal(context)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity, config } = context.value;
  const result = rt.skillProposal.writeProposal({
    stateRoot,
    identity,
    checkoutRoot,
    skilledTree,
    runId: parsed.id,
    name: parsed.options.name ?? null,
    expiryDays: config.needsYou.expiryDays,
    env: process.env,
  });
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  process.stdout.write(`bots: proposal for skill ${result.value.name} written at proposals/${parsed.id}\n`);
  return 0;
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. CHAT VERBS
// ─────────────────────────────────────────────────────────────────────────────

// Stdout carries only the conversation, so a piped session holds the messages and nothing else. A message that
// holds line feeds prints each later line on a line of its own, indented four spaces.
function printMessageLine(stream, head, text) {
  const [first, ...rest] = text.split('\n');
  stream.write(`${head}${first}\n`);
  for (const line of rest) stream.write(`    ${line}\n`);
}

// One message is one run. The message is appended first and then exactly that request is drained, so the
// reply printed here answers this message and never another conversation's.
async function chatVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  if (parsed.options.conversation !== undefined && !rt.stateRoot.isSafeSegment(parsed.options.conversation)) return usageExit('--conversation takes a safe name');
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(process.stderr, rt, context, parsed.options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  // The positional bot is checked before the loop starts or a message is read, and printed with its control characters dropped.
  // It may be an alias, which stands for its bot's id everywhere after this, the default conversation included.
  const resolved = rt.conversation.resolveBotAddress(checkoutRoot, parsed.id);
  if (!resolved.ok) {
    writeRefusal(process.stderr, rt, { reason: resolved.reason, detail: rt.conversation.cleanMessageText(parsed.id) }, parsed.options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const botId = resolved.value;
  const conversationId = parsed.options.conversation ?? botId;
  // The list names no conversation, so it runs before one is resolved and reads the folder itself.
  if (parsed.options.list === true) return listVerb(rt, context.value, checkoutRoot, botId, parsed.options.json === true);
  if (parsed.options.search !== undefined) return searchVerb(rt, context.value, checkoutRoot, botId, parsed.options.search, parsed.options.json === true);
  if (parsed.options.prune === true) return pruneVerb(rt, context.value, botId, Number(parsed.options['older-than']));
  const { stateRoot, identity } = context.value;
  const file = rt.conversation.conversationFile(stateRoot, identity, conversationId);
  if (!file.ok) return usageExit('--conversation takes a safe name');
  const chat = { rt, checkoutRoot, skilledTree, resolveEnv, stateRoot, identity, conversationId, defaultBot: botId, path: file.value };
  if (parsed.options.transcript === true) return transcriptVerb(chat, parsed.options.json === true);
  if (parsed.options.reset === true || parsed.options.delete === true) return removeVerb(chat);
  if (parsed.options.rename !== undefined) return renameVerb(chat, parsed.options.rename);
  if (parsed.options.message !== undefined) {
    const text = parsed.options.message === '-' ? readStdinText() : parsed.options.message;
    return sendMessage(chat, text, false);
  }
  return chatLoop(chat);
}

// The transcript prints what is stored, verbatim, so an injection attempt reads back exactly as it was
// typed and never as something this verb made of it. A missing file prints the empty shape and creates
// nothing, because a read is never a write.
function transcriptVerb(chat, json) {
  const read = chat.rt.conversation.readConversation(chat.path);
  if (read.skippedLines > 0) {
    const torn = read.torn ? ', the last one torn' : '';
    process.stderr.write(`bots: ${read.skippedLines} line(s) of ${chat.path} did not parse and were skipped${torn}\n`);
  }
  if (json) {
    process.stdout.write(`${JSON.stringify({ version: 1, conversationId: chat.conversationId, messages: read.messages }, null, 2)}\n`);
    return 0;
  }
  const unanswered = chat.rt.conversation.unansweredIds(read.messages);
  for (const message of read.messages) {
    const at = message.at.replace(/\.\d+Z$/, 'Z');
    const head = message.role === 'human' ? `${at} ${message.by} → ${message.botId}: ` : `${at} ${message.botId} › `;
    const text = message.role === 'human' && unanswered.has(message.id) ? `${message.text} (no reply yet)` : message.text;
    printMessageLine(process.stdout, head, text);
  }
  return 0;
}

// The values a listed title is checked against. A vault that cannot be read withholds every title
// rather than refusing the read, so the list still answers and never shows a title it could not check.
function titleSecretsFor(rt, checkoutRoot, contextValue) {
  const secrets = rt.conversation.titleSecrets(process.env, checkoutRoot, contextValue.stateRoot, contextValue.identity);
  if (secrets.withheld !== null) process.stderr.write(`bots: titles withheld: the secret vault could not be read (${secrets.withheld})\n`);
  return secrets;
}

// The list is a read: it names the conversations that hold one of the bot's messages and creates
// nothing, so a missing folder prints an empty list rather than making one. The time is printed to
// the second, the way the transcript prints it.
function listVerb(rt, contextValue, checkoutRoot, botId, json) {
  // A title comes from what was typed, so it is scanned against every stored value and never shows one.
  const secrets = titleSecretsFor(rt, checkoutRoot, contextValue);
  const conversations = rt.conversation.listConversations(contextValue.stateRoot, contextValue.identity, botId, secrets.known);
  if (json) {
    const alias = rt.conversation.botAliases(checkoutRoot).get(botId) ?? null;
    process.stdout.write(`${JSON.stringify({ version: 1, botId, alias, conversations }, null, 2)}\n`);
    return 0;
  }
  // The channel column is read from the id's shape and the ids its messages carry, so a name a person typed is never
  // shown as a channel, and the JSON document keeps the shape the screen reads.
  for (const conversation of conversations) {
    const at = conversation.lastMessageAt.replace(/\.\d+Z$/, 'Z');
    const file = rt.conversation.conversationFile(contextValue.stateRoot, contextValue.identity, conversation.conversationId);
    const messages = file.ok ? rt.conversation.readConversation(file.value).messages : [];
    // The title is the last column, because it is the one that may hold spaces.
    const title = conversation.title !== null ? `  ${conversation.title}` : '';
    process.stdout.write(`${conversation.conversationId}  ${rt.conversation.conversationChannel(conversation.conversationId, messages)}  ${at}${title}\n`);
  }
  return 0;
}

// The search is a read over the stored text of every conversation that holds one of the bot's
// messages: literal, ignoring case, newest first. A long message prints its first 160 characters on
// one line, so a hit is one line however the message was typed.
function searchVerb(rt, contextValue, checkoutRoot, botId, text, json) {
  const secrets = titleSecretsFor(rt, checkoutRoot, contextValue);
  const hits = rt.conversation.searchConversations(contextValue.stateRoot, contextValue.identity, botId, text, secrets.known);
  if (json) {
    process.stdout.write(`${JSON.stringify({ version: 1, botId, query: text, hits }, null, 2)}\n`);
    return 0;
  }
  for (const hit of hits) {
    const at = hit.message.at.replace(/\.\d+Z$/, 'Z');
    const flat = hit.message.text.replace(/\s+/g, ' ').trim();
    const excerpt = flat.length > 160 ? `${flat.slice(0, 159)}…` : flat;
    const title = hit.title !== null ? ` [${hit.title}]` : '';
    process.stdout.write(`${hit.conversationId}${title}  ${at}  ${hit.message.role}  ${excerpt}\n`);
  }
  return 0;
}

// A reset and a delete remove one conversation's file, so its text is gone rather than hidden, and
// the bot's memory is a file of its own that neither touches. A conversation that holds nothing
// is said and still exits 0, because it is already in the state the call asked for.
function removeVerb(chat) {
  const removed = chat.rt.conversation.removeConversation(chat.stateRoot, chat.identity, chat.conversationId);
  if (!removed.ok) {
    process.stderr.write(`${describeRefusal(removed)}\n`);
    return chat.rt.runner.EXIT_CODES.refused;
  }
  if (removed.value) process.stdout.write(`removed ${chat.conversationId}\n`);
  else process.stderr.write(`bots: no conversation ${chat.conversationId}, nothing removed\n`);
  return 0;
}

// A rename writes the small title file beside the conversation and never the conversation itself, so the
// record of what was said stays as it was. A title that holds a stored value is refused naming the key.
function renameVerb(chat, title) {
  const known = chat.rt.dispatch.collectAllKnownSecrets(process.env, chat.checkoutRoot, chat.stateRoot, chat.identity);
  if (!known.ok) {
    process.stderr.write(`${describeRefusal(known)}\n`);
    return chat.rt.runner.EXIT_CODES.refused;
  }
  const actor = chat.rt.actor.resolveActor({ env: process.env, scheduled: false });
  const by = actor.ok && actor.value !== null ? actor.value : 'unknown';
  const renamed = chat.rt.conversation.renameConversation({ stateRoot: chat.stateRoot, identity: chat.identity, conversationId: chat.conversationId, title, by, known: known.value });
  if (!renamed.ok) {
    if (renamed.reason === 'title-empty') return usageExit('chat --rename needs a title');
    process.stderr.write(`${describeRefusal(renamed)}\n`);
    return chat.rt.runner.EXIT_CODES.refused;
  }
  process.stdout.write(`renamed ${chat.conversationId}: ${renamed.value}\n`);
  return 0;
}

// Retention is a call an operator or a routine makes: one line per conversation removed.
function pruneVerb(rt, contextValue, botId, days) {
  const pruned = rt.conversation.pruneConversations(contextValue.stateRoot, contextValue.identity, botId, days);
  if (!pruned.ok) {
    process.stderr.write(`${describeRefusal(pruned)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  for (const conversationId of pruned.value) process.stdout.write(`removed ${conversationId}\n`);
  return 0;
}

// The line a chat at a terminal opens with: the bot, the conversation, its title and how many
// messages it holds. The title is checked against every stored value, as the list checks it, and
// left out when the vault cannot be read.
function chatOpeningLine(chat, shown, messages, env) {
  const secrets = chat.rt.conversation.titleSecrets(env, chat.checkoutRoot, chat.stateRoot, chat.identity);
  const title = chat.rt.conversation.conversationTitle(chat.stateRoot, chat.identity, chat.conversationId, messages, secrets.known).title;
  const named = title !== null ? ` "${title}"` : '';
  return `bots: chat ${shown} · conversation ${chat.conversationId}${named} · ${messages.length} messages · /help lists the commands\n`;
}

// The loop keeps one conversation open at a terminal: readline holds the history and completes the
// commands and the bot addresses, and every line is classified before it is dispatched, so a command
// never reaches a run. Its exit is 0 however its runs ended, because each run's outcome is already a
// message in the file.
async function chatLoop(chat) {
  const readline = require('node:readline');
  const tty = process.stdin.isTTY === true;
  // An alias addresses its bot as the id does, so both complete.
  const aliases = chat.rt.conversation.botAliases(chat.checkoutRoot);
  const bots = [...chat.rt.conversation.listBots(chat.checkoutRoot), ...aliases.values()].sort();
  const shown = aliases.get(chat.defaultBot) ?? chat.defaultBot;
  const commands = ['/exit', '/quit', '/help'];
  // The completer sees the whole line, so a command completes only while the line is still that
  // command and an address completes only until the first space.
  const completer = (line) => {
    const lead = line.replace(/^\s+/, '');
    if (lead.startsWith('/')) return [commands.filter((c) => c.startsWith(lead)), lead];
    if (lead.startsWith('@') && !/\s/.test(lead)) return [bots.map((b) => `@${b} `).filter((c) => c.startsWith(lead)), lead];
    return [[], line];
  };
  // The opening line and the prompt are drawn only for a person at a terminal, so a piped session
  // holds the messages and nothing else.
  if (tty) {
    const messages = chat.rt.conversation.readConversation(chat.path).messages;
    process.stderr.write(chatOpeningLine(chat, shown, messages, process.env));
  }
  const rl = readline.createInterface({ input: process.stdin, output: tty ? process.stdout : undefined, terminal: tty, historySize: 1000, completer, prompt: `[${shown}] > ` });
  // Bracketed paste is on only at a terminal, so a pasted block arrives as one draft instead of one
  // line per Enter, and it is turned off in a finally so a failed run never leaves it on.
  if (tty) process.stdout.write('\x1b[?2004h');
  // Ctrl+C at an empty prompt leaves with exit 0, and inside a draft it clears the line instead, so a
  // half-typed message is never lost to a stray interrupt.
  rl.on('SIGINT', () => {
    if (rl.line === '') {
      rl.close();
    } else {
      rl.write(null, { ctrl: true, name: 'u' });
      rl.prompt();
    }
  });
  let keyPasting = false;
  let markerPasting = false;
  let draft = [];
  // The tag is taken when readline emits the line, because the loop body runs later than that, and by
  // then a short paste has already ended and the flag is back to false.
  const pasteTags = [];
  // readline swallows the two sequences at a terminal and emits each pasted line on its own, so the
  // keys are the only place the loop can see where a paste starts and where it ends.
  if (tty) {
    process.stdin.on('keypress', (_text, key) => {
      if (key && key.name === 'paste-start') keyPasting = true;
      else if (key && key.name === 'paste-end') keyPasting = false;
    });
    rl.on('line', () => { pasteTags.push(keyPasting); });
  }
  if (tty) rl.prompt();
  try {
    for await (const raw of rl) {
      // A paste is one draft: the bytes between the two sequences keep their line feeds, and the
      // Enter after them sends the whole block as one message, so a pasted stack trace starts one
      // run and not one run per line. The handling follows a reference under another licence by
      // design only and copies no code.
      const keyPasted = tty ? pasteTags.shift() === true : false;
      let line = raw;
      if (line.includes(PASTE_START)) { markerPasting = true; line = line.split(PASTE_START).join(''); }
      if (line.includes(PASTE_END)) { markerPasting = false; line = line.split(PASTE_END).join(''); }
      if (keyPasted || markerPasting) { draft.push(line); continue; }
      const text = [...draft, line].join('\n').replace(/\n+$/, '');
      draft = [];
      const command = chatCommand(text);
      if (command === 'exit') break;
      if (command === 'help') {
        const help = [
          '/exit or /quit leaves, and so do Ctrl+D and Ctrl+C at an empty prompt',
          '/help prints this list',
          'a line that starts with @<bot-id> or @<alias> sends that one message to that bot',
          'a line that starts with / is a command, so send such a message with --message',
        ];
        for (const line of help) process.stderr.write(`bots: ${line}\n`);
      } else if (command === 'unknown') {
        process.stderr.write(`bots: unknown command: ${chat.rt.conversation.cleanMessageText(text.trim().split(/\s/)[0])}\n`);
      } else if (command === 'send') {
        // A run takes the terminal out of raw mode, so Ctrl+C reaches the whole foreground group as it
        // does for bots run, and the mode comes back in a finally so a failed run never leaves it off.
        if (tty) process.stdin.setRawMode(false);
        try {
          await sendMessage(chat, text, true);
        } finally {
          if (tty) process.stdin.setRawMode(true);
        }
      }
      if (tty) rl.prompt();
    }
  } finally {
    if (tty) process.stdout.write('\x1b[?2004l');
  }
  rl.close();
  return 0;
}

// A line is classified before it is dispatched, so a command never reaches a run and a message that has
// to start with a slash is sent with --message instead.
function chatCommand(text) {
  const trimmed = text.trim();
  if (trimmed === '') return 'skip';
  if (!trimmed.startsWith('/')) return 'send';
  const word = trimmed.split(/\s/)[0].toLowerCase();
  if (word === '/exit' || word === '/quit') return 'exit';
  if (word === '/help') return 'help';
  return 'unknown';
}

// The words a person reads when their chat message waits rather than runs, by the cause it waits on.
function deferredNotice(botId, cause) {
  if (cause === 'provider-unavailable') return `${botId}'s model provider is not answering; your message waits and runs when it is back`;
  if (cause === 'awaiting-resume-hold') return `${botId} is finishing an answered question first; your message waits and runs after it`;
  return `${botId} is busy with another run; your message waits and runs when it is free`;
}

// The append is the commit point, so every refusal runs before it and a refused message leaves no line and
// starts no run. From the append on, a failure still leaves the human message in the file, which the
// transcript reports as unanswered rather than dispatching it a second time.
// The step a run's last event word stands for. Each word is the type a log format writes, never
// text the run produced, because that text has not been scanned for secrets yet. A word the map
// lacks, and a plain-text log with no event at all, read as working.
const SEND_STEPS = new Map([
  ['system', 'starting'],
  ['assistant', 'writing'],
  ['text', 'writing'],
  ['user', 'using a tool'],
  ['tool', 'using a tool'],
  ['tool_use', 'using a tool'],
  ['tool_result', 'using a tool'],
  ['result', 'finishing'],
  ['final', 'finishing'],
]);

// How often the send looks at its run, and how far apart two step lines may be at the least.
const SEND_WATCH_MS = 200;
const SEND_STEP_GAP_MS = 1000;

function sendStep(word) {
  return (word !== null && SEND_STEPS.get(word)) || 'working';
}

// Watches the run this send started while the drain runs it. The run is found by its lease, which
// names this process as its owner, so a stop and a step line reach this send's run and never
// another run of the bot. A SIGTERM asks that run to stop and lets the drain finish recording it,
// so the send leaves only once the run is over, with no child left behind. A step line is written
// when the run's last event maps to a new step, at most once a second.
// A stop for one chat --message send can come while the CLI still loads, before the line is saved.
// The default SIGTERM would end the CLI there with the line neither saved nor refused, so main
// catches it from the start and the send ends with nothing sent, or hands it to the send's watch.
const earlyChatStop = { asked: false };
function onEarlyChatStop() {
  earlyChatStop.asked = true;
}

function watchSend(control, chat, botId, shownBot, by) {
  let stopAsked = earlyChatStop.asked;
  let stoppedRunId = null;
  let step = 'working';
  let writtenAt = Date.now();
  const tick = () => {
    const run = control.liveRunFiles(chat.stateRoot, chat.identity, botId).find((entry) => entry.ownerPid === process.pid);
    if (run === undefined) return;
    if (stopAsked) {
      if (stoppedRunId !== null) return;
      const asked = control.requestStop({ stateRoot: chat.stateRoot, identity: chat.identity, botId, by, runId: run.runId });
      if (asked.ok) stoppedRunId = run.runId;
      return;
    }
    const progress = control.readRunProgress(run.runFolder);
    const next = sendStep(progress === null ? null : progress.lastEvent);
    if (next === step || Date.now() - writtenAt < SEND_STEP_GAP_MS) return;
    step = next;
    writtenAt = Date.now();
    process.stderr.write(`· ${shownBot} · ${next}…\n`);
  };
  const onTerm = () => {
    stopAsked = true;
    tick();
  };
  process.on('SIGTERM', onTerm);
  process.removeListener('SIGTERM', onEarlyChatStop);
  const timer = setInterval(tick, SEND_WATCH_MS);
  return {
    end() {
      clearInterval(timer);
      process.removeListener('SIGTERM', onTerm);
    },
    stoppedRunId: () => stoppedRunId,
  };
}

async function sendMessage(chat, rawText, inLoop) {
  const known = chat.rt.dispatch.collectAllKnownSecrets(process.env, chat.checkoutRoot, chat.stateRoot, chat.identity);
  if (!known.ok) {
    process.stderr.write(`${describeRefusal(known)}\n`);
    return chat.rt.runner.EXIT_CODES.refused;
  }
  const actor = chat.rt.actor.resolveActor({ env: process.env, scheduled: false });
  const by = actor.ok && actor.value !== null ? actor.value : 'unknown';
  const prepared = chat.rt.conversation.prepareHumanMessage({
    checkoutRoot: chat.checkoutRoot,
    stateRoot: chat.stateRoot,
    identity: chat.identity,
    conversationId: chat.conversationId,
    defaultBot: chat.defaultBot,
    text: rawText,
    by,
    known: known.value,
    stamp: chat.rt.runner.newRunId(),
  });
  if (!prepared.ok) {
    if (prepared.reason === 'message-empty') {
      if (inLoop) return 0;
      return usageExit('chat needs a message');
    }
    if (prepared.reason === 'address-without-message') {
      const line = `chat needs a message after ${prepared.detail}`;
      if (inLoop) {
        process.stderr.write(`bots: ${line}\n`);
        return chat.rt.runner.EXIT_CODES.usage;
      }
      return usageExit(line);
    }
    if (prepared.reason === 'bot-unknown') {
      process.stderr.write(`bots: bot-unknown: ${prepared.detail}\n`);
      return chat.rt.runner.EXIT_CODES.refused;
    }
    process.stderr.write(`${describeRefusal(prepared)}\n`);
    return chat.rt.runner.EXIT_CODES.refused;
  }
  const { path: conversationPath, message, block, botId } = prepared.value;
  // The runtime loads with the event loop held, so a stop sent meanwhile is handled only on the
  // loop's next turn; one turn here lets it land before the line is saved.
  await new Promise((resolve) => setImmediate(resolve));
  if (earlyChatStop.asked) {
    process.stderr.write('bots: chat-stopped-before-sent: the stop came before the line was saved; nothing was sent\n');
    return chat.rt.runner.EXIT_CODES.refused;
  }
  const appended = chat.rt.conversation.appendMessage(conversationPath, message);
  if (!appended.ok) {
    process.stderr.write(`${describeRefusal(appended)}\n`);
    return chat.rt.runner.EXIT_CODES.runFailure;
  }
  const queued = chat.rt.queue.enqueueFromCheckout(chat.checkoutRoot, {
    kind: 'run',
    workflowId: botId,
    source: chat.rt.conversation.CHAT_SOURCE,
    eventId: message.id,
    prompt: block,
    origin: `conversation ${chat.conversationId}`,
    conversationId: chat.conversationId,
  }, chat.resolveEnv);
  if (!queued.ok) {
    process.stderr.write(`${describeRefusal(queued)}\n`);
    return chat.rt.runner.EXIT_CODES.runFailure;
  }
  const requestId = queued.value.requestId;
  // The send is in, so the screen opens a chat with this conversation's bot next time. A record
  // that fails to write is said and never fails the send.
  const remembered = chat.rt.conversation.recordLastChat(chat.stateRoot, chat.identity, chat.defaultBot);
  if (!remembered.ok) process.stderr.write(`bots: the last chat was not recorded: ${remembered.detail ?? remembered.reason}\n`);
  if (queued.value.status === 'duplicate') {
    process.stderr.write(`bots: ${requestId} duplicate\n`);
    return chat.rt.runner.EXIT_CODES.runFailure;
  }
  // A person reads the bot by its alias when it has one, while every record keeps the id.
  const shownBot = chat.rt.conversation.botDisplayName(chat.checkoutRoot, botId);
  process.stderr.write(`· ${shownBot} · working…\n`);
  const control = await runtimeModule('run-control');
  const watch = watchSend(control, chat, botId, shownBot, by);
  let drained;
  try {
    drained = await chat.rt.drain.drainQueue({
      checkoutRoot: chat.checkoutRoot,
      skilledTree: chat.skilledTree,
      env: process.env,
      resolveEnv: chat.resolveEnv,
      requestIds: [requestId],
    });
  } finally {
    watch.end();
  }
  // A stopped run is over by now, so its line says how it ended, and no reply is printed for it.
  const stoppedRunId = watch.stoppedRunId();
  if (stoppedRunId !== null) {
    process.stderr.write(`${control.stopOutcomeLine(chat.stateRoot, chat.identity, botId, stoppedRunId)}\n`);
    return chat.rt.runner.EXIT_CODES.runFailure;
  }
  if (!drained.ok) {
    process.stderr.write(`${describeRefusal(drained)}\n`);
    return chat.rt.runner.EXIT_CODES.runFailure;
  }
  const line = drained.value.lines.find((entry) => entry.requestId === requestId);
  if (line === undefined) {
    process.stderr.write(`bots: ${requestId} was not drained, the next drain runs it\n`);
    return chat.rt.runner.EXIT_CODES.waiting;
  }
  if (line.outcome === 'lost-claim') {
    process.stderr.write(`bots: ${requestId} was claimed by another drain, which runs it\n`);
    return chat.rt.runner.EXIT_CODES.waiting;
  }
  // A deferred message was not run now and was not lost: it waits in the queue and the drain runs it later.
  if (line.outcome === 'deferred') {
    process.stderr.write(`bots: ${deferredNotice(shownBot, line.reason)}\n`);
    return chat.rt.runner.EXIT_CODES.waiting;
  }
  if (line.reply !== null) printMessageLine(process.stdout, `${chat.rt.conversation.botDisplayName(chat.checkoutRoot, line.reply.botId)} › `, line.reply.text);
  if (line.outcome === 'ran' && line.run !== null) {
    if (line.run.kind === 'completed') return chat.rt.runner.EXIT_CODES.completed;
    if (line.run.kind === 'awaiting-decision') {
      process.stderr.write(`bots: answer it with: bots answer ${line.run.itemId} <text>\n`);
      return chat.rt.runner.EXIT_CODES.awaitingDecision;
    }
  }
  // A quarantined send shows the status row only a bare exit code, so it names its cause as well.
  if (line.outcome === 'quarantined') process.stderr.write(`bots: ${requestId} quarantined: ${line.reason ?? 'unknown'}\n`);
  return chat.rt.runner.EXIT_CODES.runFailure;
}

// ─────────────────────────────────────────────────────────────────────────────
// 7. MEMORY VERB
// ─────────────────────────────────────────────────────────────────────────────

// The memory verb writes where a confirmed proposal writes, so it resolves the state root under the
// drain job's environment. A shared fact needs no identity, because the shared file sits beside the
// identity folders and a checkout with no identity can still keep shared memory.
async function rememberVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  const bot = options.bot;
  if (bot !== undefined && !rt.stateRoot.isSafeSegment(bot)) {
    process.stderr.write(`bots: bot-id-invalid: ${bot}\n`);
    return 2;
  }
  const list = options.list === true;
  const forget = options.forget !== undefined;
  // The length check runs before any file is read, so an oversized fact costs no read.
  const fact = list || forget ? null : rt.memory.collapseText(parsed.args[0]);
  if (fact !== null && fact.length > rt.memory.MEMORY_LIMITS.text) {
    process.stderr.write(`bots: memory-entry-too-long: ${fact.length}\n`);
    return 2;
  }
  const config = rt.repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    writeRefusal(process.stderr, rt, config, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const stateRoot = rt.stateRoot.userStateRoot(config.value, resolveEnv);
  let path;
  // The vault belongs to the identity, so a checkout with no identity has none and shared memory
  // still works. A --bot run resolves the identity anyway, and reusing that answer keeps one lookup.
  let vaultIdentity = null;
  if (bot === undefined) {
    path = rt.memory.sharedMemoryFile(stateRoot);
  } else {
    const identity = rt.identity.resolveIdentity({ checkoutRoot, config: config.value, env: resolveEnv });
    if (!identity.ok) {
      writeRefusal(process.stderr, rt, identity, options.json === true);
      return rt.runner.EXIT_CODES.refused;
    }
    vaultIdentity = identity.value.identity;
    const file = rt.memory.botMemoryFile(stateRoot, identity.value.identity, bot);
    if (!file.ok) {
      process.stderr.write(`bots: bot-id-invalid: ${bot}\n`);
      return 2;
    }
    path = file.value;
  }
  const limits = rt.memory.MEMORY_LIMITS;
  try {
    if (list) {
      const read = rt.memory.readMemoryFile(path);
      if (options.json === true) {
        const entries = read.entries.map(({ index, id, type, date, actor, source, text, runId }) => ({ index, id, type, date, actor, source, text, ...(runId !== undefined ? { runId } : {}) }));
        const document = {
          version: 1,
          botId: bot ?? null,
          path,
          entries,
          entryCount: read.entries.length,
          byteCount: read.byteCount,
          skippedLines: read.skippedLines,
        };
        process.stdout.write(`${JSON.stringify(document)}\n`);
        return 0;
      }
      if (!require('node:fs').existsSync(path)) {
        process.stdout.write(`bots: no memory in ${path}\n`);
        return 0;
      }
      const skipped = read.skippedLines === 0 ? '' : read.skippedLines === 1 ? ', 1 line skipped' : `, ${read.skippedLines} lines skipped`;
      process.stdout.write(`bots: ${path} (${read.entries.length} of ${limits.entries} entries, ${read.byteCount} of ${limits.bytes} bytes${skipped})\n`);
      for (const entry of read.entries) {
        process.stdout.write(`\t${[entry.id, entry.type, entry.date, entry.actor, entry.source, entry.text].join('\t')}\n`);
      }
      return 0;
    }
    if (forget) {
      const id = options.forget;
      const result = rt.memory.forgetMemoryEntry(path, id);
      if (!result.ok) {
        if (result.reason === 'memory-entry-unknown') {
          process.stderr.write(`bots: memory-entry-unknown: ${id}\n`);
          return 2;
        }
        process.stderr.write(`${describeRefusal(result)}\n`);
        return rt.runner.EXIT_CODES.refused;
      }
      const { entryCount, byteCount } = result.value;
      process.stdout.write(`bots: entry ${id} forgotten from ${path} (${entryCount} of ${limits.entries} entries, ${byteCount} of ${limits.bytes} bytes)\n`);
      return 0;
    }
    const actor = rt.actor.resolveActor({
      as: options.as === undefined ? null : options.as.trim(),
      env: process.env,
      scheduled: false,
    });
    if (!actor.ok) {
      process.stderr.write(`${describeRefusal(actor)}\n`);
      return 2;
    }
    // A fact is checked against every value the vault holds, not only the environment's, because a
    // stored key would otherwise reach a prompt through the memory file. A vault that cannot be read
    // refuses the write, since a check that dropped it would pass the very value it exists to stop.
    if (vaultIdentity === null) {
      const vault = rt.identity.resolveIdentity({ checkoutRoot, config: config.value, env: resolveEnv });
      vaultIdentity = vault.ok ? vault.value.identity : null;
    }
    const allKnown = rt.dispatch.collectAllKnownSecrets(process.env, checkoutRoot, stateRoot, vaultIdentity);
    if (!allKnown.ok) {
      process.stderr.write(`bots: secret-store-unreadable: ${allKnown.detail}\n`);
      return rt.runner.EXIT_CODES.refused;
    }
    const match = rt.dispatch.findSecretLiteral(fact, allKnown.value);
    if (match !== null) {
      process.stderr.write(`bots: memory-secret: ${match.name}\n`);
      return rt.runner.EXIT_CODES.refused;
    }
    const result = rt.memory.appendMemoryEntry(path, {
      type: options.type ?? 'general',
      date: new Date().toISOString().slice(0, 10),
      actor: actor.value ?? 'unknown',
      source: 'bots remember',
      text: fact,
    }, { botId: bot ?? null });
    if (!result.ok) {
      process.stderr.write(`${describeRefusal(result)}\n`);
      return rt.runner.EXIT_CODES.refused;
    }
    const { index, entryCount, byteCount } = result.value;
    process.stdout.write(`bots: entry ${index} in ${path} (${entryCount} of ${limits.entries} entries, ${byteCount} of ${limits.bytes} bytes)\n`);
    return 0;
  } catch (error) {
    process.stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. CHANNEL VERBS
// ─────────────────────────────────────────────────────────────────────────────

// The marker the real CLI passes as its transport table. It stays empty, because channelVerb builds
// the send table from the channel config and LISTEN_TRANSPORTS, so a caller that hands its own table
// gets exactly that table and only the real CLI reaches the providers.
const CHANNEL_TRANSPORTS = Object.freeze({});

// The transports bots channel listen can run, keyed by channel name: the runtime module and the
// factory it exports. Each later transport adds one row. A row marked announces prints its own ready
// line once it has bound its port, so listen prints none for it. A row marked private prints its ready
// line without the probed name, because that name is the account's phone number and the job writes
// this line to its log.
const LISTEN_TRANSPORTS = Object.freeze({
  telegram: Object.freeze({ module: 'channel-telegram', create: 'createTelegramTransport' }),
  slack: Object.freeze({ module: 'channel-slack', create: 'createSlackTransport' }),
  signal: Object.freeze({ module: 'channel-signal', create: 'createSignalTransport', private: true }),
  whatsapp: Object.freeze({ module: 'channel-whatsapp', create: 'createWhatsAppTransport', announces: true }),
  terminal: Object.freeze({ module: 'channel-terminal', create: 'createTerminalTransport' }),
});

// The channel verbs write the roster, the channel config and the link record under the drain job's
// environment, the same place the answer path reads the roster from, so the two never disagree.
async function channelVerb(rt, parsed, checkoutRoot, resolveEnv, transports, io) {
  const context = rt.queue.queueContext(checkoutRoot, resolveEnv);
  if (!context.ok) {
    writeRefusal(io.stderr, rt, context, parsed.options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const { identity, stateRoot } = context.value;
  // Setup builds its own module table, terminal and host, so it dispatches here, before the other
  // channel verbs load the modules only they read.
  if (parsed.args[0] === 'setup') return setupVerb(parsed, { rt, checkoutRoot, stateRoot, identity }, io);
  const [channel, link, queue, approval] = await Promise.all([runtimeModule('channel'), runtimeModule('channel-link'), runtimeModule('channel-queue'), runtimeModule('channel-approval')]);
  const [sub, first, second] = parsed.args;
  const refused = rt.runner.EXIT_CODES.refused;
  let result;
  if (sub === 'list') {
    const config = channel.readChannelConfig(stateRoot, identity);
    if (!config.ok) {
      writeRefusal(io.stderr, rt, config, parsed.options.json === true);
      return refused;
    }
    const links = link.readLinks(stateRoot, identity);
    if (!links.ok) {
      writeRefusal(io.stderr, rt, links, parsed.options.json === true);
      return refused;
    }
    const index = approval.readApprovalIndex(stateRoot, identity);
    if (!index.ok) {
      writeRefusal(io.stderr, rt, index, parsed.options.json === true);
      return refused;
    }
    const prompts = Object.values(index.value.index.prompts);
    const entries = queue.listQueueEntries(stateRoot, identity);
    const rows = Object.keys(config.value.channels).sort().map((name) => {
      const entry = config.value.channels[name];
      const linkedChats = Object.values(links.value.links).filter((record) => record.channel === name).length;
      const queueDepth = entries.filter((queued) => queued.channel === name && (queued.state === 'queued' || queued.state === 'sending')).length;
      const held = prompts.filter((prompt) => prompt.channel === name).length;
      const health = channel.readListenerHealth(stateRoot, identity, name);
      return { name, enabled: entry.enabled, secret: entry.secret, linkedChats, queueDepth, held, listener: health.state, listenerSince: health.state === 'up' ? health.since : null };
    });
    // Only an actor with a refusal on record is listed, sorted by name so two reads print the same order.
    const notApprover = index.value.index.notApprover;
    const refusedActors = Object.keys(notApprover).sort().filter((actor) => notApprover[actor].failures > 0);
    // A WhatsApp chat takes free text only inside its window, so each linked chat shows whether a send to it would go out now.
    const now = new Date();
    const windows = Object.values(links.value.links)
      .filter((record) => record.channel === 'whatsapp')
      .map((record) => ({ chatId: record.chatId, window: channel.whatsappWindow(stateRoot, identity, record.chatId.replace(/^\+/, ''), now) }))
      .sort((left, right) => (left.chatId < right.chatId ? -1 : left.chatId > right.chatId ? 1 : 0))
      .map(({ chatId, window }) => ({
        channel: 'whatsapp',
        chatId,
        state: window.state,
        until: window.state === 'open' ? window.until : null,
        since: window.state === 'closed' ? window.since : null,
      }));
    if (parsed.options.json === true) {
      io.stdout.write(`${JSON.stringify({ version: 1, channels: rows, notApprover: refusedActors.map((actor) => ({ actor, failures: notApprover[actor].failures, lastAttemptAt: notApprover[actor].lastAt })), windows })}\n`);
      return 0;
    }
    if (rows.length === 0) {
      io.stderr.write('bots: no channel configured\n');
      io.stderr.write(`${EMPTY_TEACHING.channels}\n`);
    }
    for (const row of rows) {
      io.stdout.write(`${row.name} ${row.enabled ? 'enabled' : 'disabled'} secret ${row.secret} linked ${row.linkedChats} queued ${row.queueDepth}\n`);
      io.stdout.write(`listener ${row.name} ${row.listener === 'up' ? `up since ${row.listenerSince}` : 'down'}\n`);
    }
    const heldByChat = new Map();
    for (const prompt of prompts) {
      const chatKey = `${prompt.channel}\u0000${prompt.conversation}`;
      heldByChat.set(chatKey, (heldByChat.get(chatKey) ?? 0) + 1);
    }
    for (const [chatKey, count] of [...heldByChat.entries()].sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))) {
      const [heldChannel, conversation] = chatKey.split('\u0000');
      io.stdout.write(`held ${heldChannel} ${conversation} ${count}\n`);
    }
    for (const entry of windows) {
      const detail = entry.state === 'open' ? ` until ${entry.until}` : entry.state === 'closed' ? ` since ${entry.since}` : '';
      io.stdout.write(`window ${entry.channel} ${entry.chatId} ${entry.state}${detail}\n`);
    }
    for (const actor of refusedActors) {
      io.stdout.write(`notApprover ${actor} ${notApprover[actor].failures}\n`);
    }
    return 0;
  }
  if (sub === 'drain') {
    const table = transports === CHANNEL_TRANSPORTS ? await sendTransports(channel, stateRoot, identity, checkoutRoot, resolveEnv, io) : { ok: true, value: transports };
    if (!table.ok) {
      io.stderr.write(`${describeRefusal(table)}\n`);
      return refused;
    }
    const report = await queue.drainQueue({ stateRoot, identity, transports: table.value, hooks: drainHooks(approval, stateRoot, identity) });
    for (const line of report.lines) {
      const note = line.note === null ? '' : ` (${line.note})`;
      io.stdout.write(`bots: channel ${line.channel}: ${line.key} ${line.state}${note}\n`);
    }
    for (const entry of report.unknown) io.stderr.write(`${queue.m21Line(entry)}\n`);
    if (report.refusal !== null) {
      io.stderr.write(`bots: ${report.refusal.reason}: ${report.refusal.detail}\n`);
      return refused;
    }
    // An entry that merely stays queued changes no exit code.
    return report.failed > 0 || report.unknown.length > 0 ? 1 : 0;
  }
  if (sub === 'send') {
    const [name, conversation, text] = parsed.args.slice(1);
    const links = link.readLinks(stateRoot, identity);
    if (!links.ok) {
      io.stderr.write(`${describeRefusal(links)}\n`);
      return refused;
    }
    if (links.value.links[link.linkKey(name, conversation)] === undefined) {
      io.stderr.write(`bots: channel-unlinked: ${name}:${conversation}; link it with bots channel link ${name}\n`);
      return refused;
    }
    const known = rt.dispatch.collectAllKnownSecrets(io.env, checkoutRoot, stateRoot, identity);
    if (!known.ok) {
      io.stderr.write(`${describeRefusal(known)}\n`);
      return refused;
    }
    const hit = rt.dispatch.findSecretLiteral(text, known.value);
    if (hit !== null) {
      io.stderr.write(`bots: channel-send-secret: the text holds a literal of ${hit.kind} ${hit.name}\n`);
      return refused;
    }
    const now = new Date();
    const key = queue.sendKey(name, conversation, text, now);
    const queued = queue.enqueueChannel({ stateRoot, identity, key, channel: name, conversationId: conversation, text, now });
    if (!queued.ok) {
      io.stderr.write(`${describeRefusal(queued)}\n`);
      return refused;
    }
    const table = transports === CHANNEL_TRANSPORTS ? await sendTransports(channel, stateRoot, identity, checkoutRoot, resolveEnv, io) : { ok: true, value: transports };
    if (!table.ok) {
      io.stderr.write(`${describeRefusal(table)}\n`);
      return refused;
    }
    const report = await queue.drainQueue({ stateRoot, identity, transports: table.value, only: key, now, hooks: drainHooks(approval, stateRoot, identity) });
    for (const entry of report.unknown) io.stderr.write(`${queue.m21Line(entry)}\n`);
    if (report.refusal !== null) {
      io.stderr.write(`bots: ${report.refusal.reason}: ${report.refusal.detail}\n`);
      return refused;
    }
    const final = queue.readQueueEntry(stateRoot, identity, key);
    const state = final.ok ? final.value.state : 'unknown';
    io.stdout.write(`bots: channel ${name}: ${key} ${state}\n`);
    // A second send inside one minute is the same key, so it enqueues nothing and sends nothing again.
    return state === 'delivered' ? 0 : 1;
  }
  if (sub === 'listen') {
    return listenVerb(rt, { stateRoot, identity, checkoutRoot, resolveEnv, name: first, channel, queue, approval }, io);
  }
  if (sub === 'link') {
    const actor = rt.actor.resolveActor({
      as: parsed.options.as === undefined ? null : parsed.options.as.trim(),
      env: io.env,
      scheduled: false,
    });
    if (!actor.ok) {
      io.stderr.write(`${describeRefusal(actor)}\n`);
      return 2;
    }
    result = link.startLink({ stateRoot, identity, channel: first, actor: actor.value, secret: parsed.options.secret ?? null });
    if (result.ok) io.stdout.write(`${channel.REPLIES.M09({ channel: first, code: result.value.code })}\n`);
  } else if (sub === 'unlink') {
    result = link.unlinkChannel(stateRoot, identity, first);
  } else if (first === 'list') {
    const roster = link.readRoster(stateRoot, identity);
    if (roster === null) {
      io.stderr.write('bots: no roster\n');
      io.stderr.write(`${EMPTY_TEACHING.roster}\n`);
      return 0;
    }
    io.stdout.write(`owner ${roster.owner}\n`);
    for (const member of roster.members) io.stdout.write(`member ${member}\n`);
    return 0;
  } else if (first === 'add') {
    result = link.rosterAdd(stateRoot, identity, second, parsed.options.role ?? 'member');
  } else {
    result = link.rosterRemove(stateRoot, identity, second);
    if (result.ok && !result.value.removed) io.stderr.write(`bots: ${second} is not on the roster\n`);
  }
  if (!result.ok) {
    io.stderr.write(`${describeRefusal(result)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  return 0;
}

// The drain writes a prompt's approval index entry before it goes sending and removes it when the send fails, because the queue module may not import the approval module.
// Before each pass it queues the rewrite of every prompt answered on the host, with the pass's own instant, so the same pass sends it.
function drainHooks(approval, stateRoot, identity) {
  return {
    beforeSend: (entry) => {
      const written = approval.writePromptEntry({ stateRoot, identity, itemId: entry.itemId, channel: entry.channel, conversation: entry.conversationId });
      return written.ok ? { ok: true, value: { choices: written.value.choices } } : written;
    },
    afterFailed: (entry) => { approval.removePromptEntry(stateRoot, identity, entry.itemId, { channel: entry.channel, conversation: entry.conversationId }); },
    beforePass: (now) => { approval.queueAnsweredPromptEdits({ stateRoot, identity, now }); },
  };
}

// The send table the real CLI drains through: one transport per configured channel that has a
// listen row, built with that channel's own secret name, so drain and send reach the provider.
async function sendTransports(channel, stateRoot, identity, checkoutRoot, resolveEnv, io) {
  const config = channel.readChannelConfig(stateRoot, identity);
  if (!config.ok) return config;
  const table = {};
  for (const name of Object.keys(config.value.channels).sort()) {
    const row = LISTEN_TRANSPORTS[name];
    if (row === undefined || name === 'terminal') continue;
    const entry = config.value.channels[name];
    const mod = await runtimeModule(row.module);
    table[name] = mod[row.create]({
      stateRoot,
      identity,
      checkoutRoot,
      secretName: entry.secret,
      env: io.env,
      resolveEnv,
      log: (line) => io.stderr.write(`${line}\n`),
    });
  }
  return { ok: true, value: table };
}

// A context key whose io value is undefined is left out, so the transport's own default applies.
function whenGiven(key, value) {
  return value === undefined ? {} : { [key]: value };
}

// The open needs-you items of one identity, newest first, each with the text a chat without buttons
// receives. A record that does not read still prints the question, because a prompt a person cannot
// see is a prompt nobody answers.
function openPrompts(needsYou, runRecord, delivery, stateRoot, identity, env) {
  return needsYou.listNeedsYouItems(stateRoot, identity).items
    .filter((listing) => listing.state === 'open')
    .reverse()
    .map(({ item }) => {
      const read = runRecord.readRunRecord(stateRoot, identity, item.runId);
      let text;
      if (read.ok) {
        const message = delivery.deliveryMessage(read.value.record, item, stateRoot, env);
        text = `${message.title}\n${message.body}\n\n${delivery.choiceBlock(item, 'text')}`;
      } else {
        text = `Needs-you item ${item.id}: ${item.question}\n\n${delivery.choiceBlock(item, 'text')}`;
      }
      return { itemId: item.id, botId: item.botId, options: item.options, expiresAt: item.expiresAt, text };
    });
}

// One transport runs until it is stopped, so a chat reaches a bot with no public URL and no daemon.
// The lease is taken before the transport is built and released on every exit path, because two
// Telegram pollers draw HTTP 409 and two Slack sockets double every event. Each inbound turn starts
// one drain pass, so a reply leaves the queue without a second process.
async function listenVerb(rt, ctx, io) {
  const { stateRoot, identity, checkoutRoot, resolveEnv, name, channel, queue, approval } = ctx;
  const row = LISTEN_TRANSPORTS[name];
  const refused = rt.runner.EXIT_CODES.refused;

  // The config holds the secret name and never a value, so a channel with no entry reads its own name.
  let secretName = null;
  if (name !== 'terminal') {
    const config = channel.readChannelConfig(stateRoot, identity);
    if (!config.ok) {
      io.stderr.write(`${describeRefusal(config)}\n`);
      return refused;
    }
    secretName = config.value.channels[name]?.secret ?? name;
  }

  const lease = channel.acquireListenLease(stateRoot, identity, name);
  if (!lease.ok) {
    io.stderr.write(`bots: channel-listening: ${lease.detail}\n`);
    return refused;
  }

  // Each entry is a cleanup call rather than a target and event pair, because a signal target is an
  // EventTarget with removeEventListener while a process target has removeListener.
  const listeners = [];
  const removeListeners = () => {
    for (const remove of listeners) remove();
    listeners.length = 0;
  };
  let timer = null;

  try {
    const mod = await runtimeModule(row.module);
    let context;
    if (name === 'terminal') {
      const [needsYou, runRecord, delivery] = await Promise.all([
        runtimeModule('needs-you'),
        runtimeModule('run-record'),
        runtimeModule('delivery'),
      ]);
      context = {
        stateRoot,
        identity,
        checkoutRoot,
        // A confirm installs a skill proposal into the tree bots skill propose read, the one this verb resolved.
        skilledTree: io.skilledTree,
        env: io.env,
        resolveEnv,
        osUser: osUser() ?? undefined,
        input: io.stdin ?? process.stdin,
        output: io.stdout,
        listOpen: () => openPrompts(needsYou, runRecord, delivery, stateRoot, identity, io.env),
        knownSecrets: () => rt.dispatch.collectAllKnownSecrets(io.env, checkoutRoot, stateRoot, identity),
        // The same request drain the chat verb runs, so a terminal message is one run.
        drainRequest: async (requestId) => {
          const drained = await (rt.drain ?? await runtimeModule('request-drain')).drainQueue({
            checkoutRoot,
            skilledTree: io.skilledTree,
            env: io.env,
            resolveEnv,
            requestIds: [requestId],
          });
          if (!drained.ok) {
            io.stderr.write(`${describeRefusal(drained)}\n`);
            return null;
          }
          const line = drained.value.lines.find((entry) => entry.requestId === requestId);
          return line !== undefined && line.reply !== null ? { botId: line.reply.botId, text: line.reply.text } : null;
        },
        stamp: () => rt.runner.newRunId(),
      };
    } else {
      context = {
        stateRoot,
        identity,
        checkoutRoot,
        skilledTree: io.skilledTree,
        secretName,
        env: io.env,
        resolveEnv,
        ...whenGiven('fetch', io.fetch),
        ...whenGiven('socket', io.socket),
        ...whenGiven('sleep', io.sleep),
        ...whenGiven('daemonUrl', io.daemonUrl),
        ...whenGiven('listenPort', io.listenPort),
        log: (line) => io.stderr.write(`${line}\n`),
      };
    }
    const transport = mod[row.create](context);

    // The probe reads the secret before it makes any network call, so a missing one is refused here.
    if (name !== 'terminal') {
      const probe = await transport.probe();
      if (probe.ok) {
        if (row.announces !== true) io.stderr.write(row.private === true ? `bots: ${name} ready\n` : `bots: ${name} ready as ${probe.name}\n`);
      } else if (probe.kind === 'secret') {
        const detail = probe.detail === undefined ? '' : `: ${probe.detail}`;
        io.stderr.write(`bots: ${probe.reason}${detail}\n`);
        return refused;
      } else if (probe.kind === 'rejected') {
        // The fix names the secret to replace, as the same probe failure does under channel setup.
        const fix = name === 'slack'
          ? `check secrets ${secretName} (xapp-) and ${secretName}-bot (xoxb-)`
          : `set a new one with bots secret set ${secretName}`;
        io.stderr.write(`bots: ${name} rejected the credential: ${fix}\n`);
        return 1;
      } else if (probe.kind === 'unreachable') {
        io.stderr.write(`bots: channel-daemon-unreachable: ${probe.detail}; start it with bots enable daemon:signal\n`);
        return refused;
      } else {
        io.stderr.write(`bots: ${name} probe failed: ${probe.detail}\n`);
        return 1;
      }
    }

    // One pass chains onto the last, so two passes never overlap. Only this channel's lines print,
    // because the pass reads every queue entry and another channel's entries stay queued here.
    let draining = Promise.resolve();
    const drainOwn = () => {
      draining = draining.then(async () => {
        const report = await queue.drainQueue({
          stateRoot,
          identity,
          transports: { [name]: transport },
          hooks: drainHooks(approval, stateRoot, identity),
        });
        for (const line of report.lines) {
          if (line.channel !== name) continue;
          const note = line.note === null ? '' : ` (${line.note})`;
          io.stdout.write(`bots: channel ${line.channel}: ${line.key} ${line.state}${note}\n`);
        }
        for (const entry of report.unknown) {
          if (entry.channel !== name) continue;
          io.stderr.write(`${queue.m21Line(entry)}\n`);
        }
        if (report.refusal !== null) io.stderr.write(`bots: ${report.refusal.reason}: ${report.refusal.detail}\n`);
      }).catch((error) => {
        io.stderr.write(`bots: channel ${name} drain failed: ${error instanceof Error ? error.message : String(error)}\n`);
      });
      return draining;
    };

    if (name !== 'terminal') {
      timer = setInterval(drainOwn, io.tickMs ?? 60_000);
      timer.unref();
    }

    const stop = () => { void transport.stop(); };
    if (io.signal !== undefined) {
      io.signal.addEventListener('abort', stop, { once: true });
      listeners.push(() => io.signal.removeEventListener('abort', stop));
      if (io.signal.aborted) stop();
    } else {
      process.once('SIGINT', stop);
      process.once('SIGTERM', stop);
      listeners.push(() => process.removeListener('SIGINT', stop), () => process.removeListener('SIGTERM', stop));
    }

    const sink = { push: () => { if (name !== 'terminal') void drainOwn(); } };
    await transport.start(sink);
    if (timer !== null) clearInterval(timer);
    await draining;
    return 0;
  } catch (error) {
    io.stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  } finally {
    if (timer !== null) clearInterval(timer);
    channel.releaseListenLease(stateRoot, identity, name, lease.value);
    removeListeners();
  }
}

/**
 * The refusal a bot child gets for bots setup and bots channel setup, whatever form either takes.
 *
 * Every form is refused, --check included, because the check reads the state a bot run must not
 * shape its answer on. The words are read leniently, an option skipped without asking whether it
 * takes a value, so the bar holds whatever the parser would make of the same argv. A known option
 * that does take a value skips its value too, so the value is never read as one of the words. An
 * unknown option is skipped alone, because guessing that it takes a value could hide the words
 * after it. A `--` ends the options the way the parser ends them, so every token after it is read
 * as a word and a value still pending is not skipped.
 *
 * @param {string[]} argv - The arguments after the script name
 * @param {Object} env - The environment to read the bot child markers from
 * @returns {string|null} The refusal line, or null when this is not a setup request
 */
function setupBarRefusal(argv, env) {
  if (!isBotChild(env)) return null;
  const words = barWords(argv);
  if (words[0] !== 'setup' && (words[0] !== 'channel' || words[1] !== 'setup')) return null;
  return 'bots: child-write-refused: setup runs no write inside a bot run';
}

/**
 * The words of an argv read leniently, the way the setup bar reads them, so a bar holds whatever
 * the parser would make of the same argv.
 *
 * An option is skipped without asking whether it takes a value, and a known option that does take
 * one skips its value too, so the value is never read as one of the words. An unknown option is
 * skipped alone, because guessing that it takes a value could hide the words after it. A `--` ends
 * the options the way the parser ends them, so every token after it is read as a word and a value
 * still pending is not skipped.
 *
 * @param {string[]} argv - The arguments after the script name
 * @returns {string[]} The positional words, in order
 */
function barWords(argv) {
  const words = [];
  let skipValue = false;
  let optionsDone = false;
  for (const token of argv) {
    if (!optionsDone && token === '--') {
      optionsDone = true;
      skipValue = false;
      continue;
    }
    if (skipValue) {
      skipValue = false;
      continue;
    }
    if (!optionsDone && token.startsWith('-')) {
      const name = token.slice(2);
      skipValue = token.startsWith('--') && KNOWN_OPTIONS.has(name) && !FLAG_OPTIONS.has(name);
      continue;
    }
    words.push(token);
  }
  return words;
}

/**
 * The refusal a bot child gets for bots intake listen, whatever form it takes.
 *
 * Every form is refused before its own argument checks, because a bot child that started a
 * listener could queue runs for every event bot.
 *
 * @param {string[]} argv - The arguments after the script name
 * @param {Object} env - The environment to read the bot child markers from
 * @returns {string|null} The refusal line, or null when this is not an intake request
 */
function intakeBarRefusal(argv, env) {
  if (!isBotChild(env)) return null;
  if (barWords(argv)[0] !== 'intake') return null;
  return 'bots: child-write-refused: intake runs no write inside a bot run';
}

/**
 * The refusal a bot child gets for the grants verb, whatever form it takes.
 *
 * Every form is refused, the list included and with or without an action or an id, because a bot
 * that could read or revoke the grants could learn or change what it may do without asking.
 *
 * @param {string[]} argv - The arguments after the script name
 * @param {Object} env - The environment to read the bot child markers from
 * @returns {string|null} The refusal line, or null when this is not a grants request
 */
function grantsBarRefusal(argv, env) {
  if (!isBotChild(env)) return null;
  if (barWords(argv)[0] !== 'grants') return null;
  return 'bots: child-write-refused: grants is refused inside a bot run';
}

/**
 * The refusal a bot child gets for bots workflow approve, whatever form it takes.
 *
 * Every form is refused, with or without an id, because an approval a bot run wrote would let the
 * drain follow a chain the operator never read. The check is a read and stays open.
 *
 * @param {string[]} argv - The arguments after the script name
 * @param {Object} env - The environment to read the bot child markers from
 * @returns {string|null} The refusal line, or null when this is not an approve request
 */
function workflowBarRefusal(argv, env) {
  if (!isBotChild(env)) return null;
  const words = barWords(argv);
  if (words[0] !== 'workflow' || words[1] !== 'approve') return null;
  return 'bots: child-write-refused: workflow runs no write inside a bot run';
}

/**
 * Ask one typed yes before any command that changes this host and read the answer from the terminal.
 *
 * Every brew install, every launchd job and the first roster owner reaches this machine only
 * through this one confirm, so only a typed `yes` lets a host change run. The commands are printed
 * first, so the question is about the exact commands a yes would run, and there is no --yes flag
 * that could answer it in advance.
 *
 * @param {string[]} commands - The exact commands a yes would run
 * @param {Object} io - The streams to print on and the reader that answers
 * @returns {boolean} True only when the answer is exactly `yes`
 */
function confirmChange(commands, io) {
  for (const command of commands) io.stdout.write(`  ${command}\n`);
  io.stderr.write('Type yes to run them: ');
  const answer = io.readLine().replace(/\r+$/, '').trim();
  return answer === 'yes';
}

// One typed line, read a byte at a time so the read stops at the answer instead of swallowing the
// bytes of whatever the operator types next. Echo stays on, because this line is an answer the
// operator should see and never a stored value.
// Reading process.stdin.isTTY opens a tty stream, which turns fd 0 non-blocking, so a read before
// the operator types throws EAGAIN; the read then waits 50 ms and tries again.
function readTerminalLine() {
  const fs = require('node:fs');
  const bytes = [];
  const one = Buffer.alloc(1);
  const pause = new Int32Array(new SharedArrayBuffer(4));
  for (;;) {
    let read;
    try {
      read = fs.readSync(0, one, 0, 1, null);
    } catch (error) {
      if (error && error.code === 'EAGAIN') {
        Atomics.wait(pause, 0, 0, 50);
        continue;
      }
      throw error;
    }
    if (read === 0 || one[0] === 0x0a) break;
    bytes.push(one[0]);
  }
  return Buffer.from(bytes).toString('utf8');
}

/**
 * The terminal a channel setup step prints to and asks through.
 *
 * A caller that hands its own reader answers the yes from a string, so a test drives setup with no
 * keyboard, and the real CLI reads the terminal. A prompt that refuses writes its reason and
 * answers null, so the step waits for the operator instead of failing the run.
 *
 * @param {Object} io - The env, streams, reader and secret prompt of this run
 * @returns {Object} The SetupIo the runtime's setup verbs take
 */
function setupTerminal(io) {
  return {
    out: (line) => io.stdout.write(`${line}\n`),
    confirm: (commands) =>
      confirmChange(commands, {
        stdout: io.stdout,
        stderr: io.stderr,
        readLine: io.readLine ?? readTerminalLine,
      }),
    promptSecret: async (name) => {
      const read = readSecretFromPrompt(name);
      if (read.refusal !== undefined) {
        io.stderr.write(`${read.refusal}\n`);
        return null;
      }
      return read.value;
    },
    runInteractive: (argv) => spawnSync(argv[0], argv.slice(1), { stdio: 'inherit', env: io.env }).status,
  };
}

/**
 * The host a channel setup step probes and runs commands on.
 *
 * Each seam a step touches is built here, so the real CLI reads this machine's clock, package
 * manager and network, and a test hands fakes in through io instead of touching any of them.
 *
 * @param {Object} io - The env, sleep and fetch of this run, plus the seams a test fakes
 * @returns {Object} The SetupHost the runtime's setup verbs take
 */
function setupHostFor(io) {
  return {
    env: io.env,
    run: (argv) => {
      const run = spawnSync(argv[0], argv.slice(1), { encoding: 'utf8', env: io.env });
      return { status: run.status, stdout: run.stdout, stderr: run.stderr };
    },
    now: () => new Date(),
    sleep: io.sleep ?? ((ms) =>
      new Promise((resolve) => {
        setTimeout(resolve, ms);
      })),
    randomHex: (bytes) => require('node:crypto').randomBytes(bytes).toString('hex'),
    fetch: io.fetch ?? globalThis.fetch,
  };
}

/**
 * Take one channel from nothing to a linked chat.
 *
 * A --check run reads only local state, so it answers with no tty, no network and no provider call.
 * Without a tty and without --check nobody can answer the yes a host change needs, so the run
 * prints every command that would run and stops. Nothing is written on that path, the setup record
 * included.
 *
 * @param {Object} parsed - The parsed verb, with the channel second in args
 * @param {Object} context - The runtime, the checkout, the state root and the identity
 * @param {Object} io - The env, streams and seams this run uses
 * @returns {Promise<number>} The exit code
 */
async function setupVerb(parsed, context, io) {
  const { rt, checkoutRoot, stateRoot, identity } = context;
  const channel = parsed.args[1];
  const [setup, steps] = await Promise.all([runtimeModule('channel-setup'), runtimeModule('setup-steps')]);
  // --as names the operator the first roster owner is attributed to. A name this machine cannot
  // take is a usage mistake the run stops on. With no --as a refused actor is null, so the roster
  // step fails with the line that names what is missing instead of writing an owner nobody answers to.
  const resolved = rt.actor.resolveActor({
    as: parsed.options.as === undefined ? null : parsed.options.as.trim(),
    env: io.env,
    scheduled: false,
  });
  if (!resolved.ok && parsed.options.as !== undefined) {
    io.stderr.write(`${describeRefusal(resolved)}\n`);
    return 2;
  }
  const options = {
    stateRoot,
    identity,
    checkoutRoot,
    channel,
    actor: resolved.ok ? resolved.value : null,
    secret: parsed.options.secret ?? null,
    hostname: parsed.options.hostname ?? null,
    io: setupTerminal(io),
    host: setupHostFor(io),
    jobs: setup.installerJobs({ checkoutRoot, skilledTree: io.skilledTree, stateRoot, identity, env: io.env }),
  };
  if (parsed.options.tunnel !== undefined) options.tunnel = parsed.options.tunnel;
  const refused = rt.runner.EXIT_CODES.refused;

  // A check reads only this machine's own state, so it asks nothing, starts nothing and makes no
  // provider call. It is also the one form a script can run, so it needs no tty.
  if (parsed.options.check === true) {
    const checked = await setup.checkChannel(options);
    if (!checked.ok) {
      writeRefusal(io.stderr, rt, checked, parsed.options.json === true);
      return refused;
    }
    if (parsed.options.json === true) {
      io.stdout.write(`${JSON.stringify(checked.value.document)}\n`);
      return checked.value.exit;
    }
    for (const row of checked.value.rows) {
      const detail = row.detail === null ? '' : `: ${row.detail}`;
      io.stdout.write(`${row.id} ${row.state}${detail}\n`);
    }
    return checked.value.exit;
  }

  // Without a tty nobody can answer the yes a brew install or a launchd job needs, so the run shows
  // the commands that would need one and stops before the first write. Nothing reaches the state
  // root on this path, so a piped or scheduled run can never half set a channel up.
  const tty = typeof io.tty === 'boolean' ? io.tty : process.stdin.isTTY === true;
  if (!tty) {
    if (parsed.options.remove === true) {
      io.stderr.write('bots: setup-needs-tty: nothing changed\n');
      return steps.SETUP_EXIT.needsTty;
    }
    const plan = await setup.planChannel(options);
    if (!plan.ok) {
      writeRefusal(io.stderr, rt, plan, parsed.options.json === true);
      return refused;
    }
    for (const command of plan.value) io.stdout.write(`  ${command}\n`);
    io.stderr.write('bots: setup-needs-tty: nothing changed\n');
    return steps.SETUP_EXIT.needsTty;
  }

  const removing = parsed.options.remove === true;
  const outcome = removing ? await setup.removeChannel(options) : await setup.setupChannel(options);
  const detail = outcome.kind !== 'done' && outcome.detail !== null ? `: ${outcome.detail}` : '';
  if (outcome.kind === 'done') {
    io.stdout.write(`bots: ${channel} ${removing ? 'removed' : 'setup done'}\n`);
  } else if (outcome.kind === 'failed') {
    io.stderr.write(`bots: setup-step-failed: ${outcome.step}${detail}\n`);
  } else {
    io.stderr.write(`bots: setup-waiting: ${outcome.step}${detail}\n`);
  }
  return steps.outcomeExit(outcome);
}

/**
 * The body of every channel verb. It takes the transport table and writes only to the streams it is
 * given, so this file passes the real table and a test passes a fake one without spawning the CLI.
 *
 * @param {string[]} argv - The arguments after the script name, the channel verb first
 * @param {Object} transports - The send table, CHANNEL_TRANSPORTS for the real CLI
 * @param {Object} [io] - Optional env, stdout and stderr to use in place of the process ones
 * @returns {Promise<number>} The exit code
 */
async function runChannelVerb(argv, transports, io = {}) {
  const env = io.env ?? process.env;
  const stdout = io.stdout ?? process.stdout;
  const stderr = io.stderr ?? process.stderr;
  // A parsed setup must never run inside a bot run, so the bar answers before the parser does.
  const setupBar = setupBarRefusal(argv, env);
  if (setupBar !== null) { stderr.write(`${setupBar}\n`); return 2; }
  const parsed = parseArgs(argv);
  if (parsed.help) { stdout.write(`${USAGE}\n`); return 0; }
  const problem = parsed.error ?? (parsed.verb === 'channel' ? null : 'runChannelVerb takes the channel verb');
  if (problem) { stderr.write(`bots: ${problem}\n`); stderr.write(`${USAGE}\n`); return 2; }
  // A bot child that linked a chat or wrote the roster could answer its own questions, so the
  // channel group writes nothing inside a bot run. Listing the roster is a read and stays open.
  const read = (parsed.args[0] === 'roster' && parsed.args[1] === 'list') || parsed.args[0] === 'list';
  if (!read && isBotChild(env)) { stderr.write('bots: child-write-refused: channel runs no write inside a bot run\n'); return 2; }
  const actorProblem = checkActorOptions(parsed);
  if (actorProblem) { stderr.write(`bots: ${actorProblem.message}\n`); stderr.write(`${USAGE}\n`); return 2; }
  // A listener on a chat channel reads the queue, the secret check and the actor, so it loads those
  // three and never the runner. The terminal channel answers in place and drains a request, so it
  // takes the full load.
  const lightListen = parsed.args[0] === 'listen' && parsed.args[1] !== 'terminal';
  const rt = lightListen
    ? await loadLight([['queue', 'request-queue'], ['dispatch', 'dispatch'], ['actor', 'actor']])
    : await loadRuntime();
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  const resolveEnv = rt.installer.jobEnv({ checkoutRoot, botId: rt.installer.DRAIN_ID, env });
  try {
    return await channelVerb(rt, parsed, checkoutRoot, resolveEnv, transports, {
      env,
      stdout,
      stderr,
      skilledTree: skilledTreeFor(rt, parsed, checkoutRoot),
      fetch: io.fetch,
      socket: io.socket,
      stdin: io.stdin,
      tty: io.tty,
      readLine: io.readLine,
      sleep: io.sleep,
      tickMs: io.tickMs,
      signal: io.signal,
      daemonUrl: io.daemonUrl,
      listenPort: io.listenPort,
    });
  } catch (error) {
    stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

/**
 * The body of bots setup: take one repository from nothing to a first bot, in two stages.
 *
 * Stage one needs no installed package, so it runs before the runtime loads and installs the two
 * runtimes' dependencies after a typed yes. Stage two loads the runtime and walks the first-run
 * steps on the engine the channel setup uses. A --check run reads only local state, so it needs no
 * tty. Without a tty nobody can answer a yes, so the run prints every command a yes would run and
 * stops before the first write. It writes only to the streams it is given, so a test drives it in
 * process with fake seams.
 *
 * @param {string[]} argv - The arguments after the script name, the setup verb first
 * @param {Object} [io] - Optional env, streams, tty and reader, plus the host, jobs, jobsFor, runInteractive, checker, channel and bootstrap seams a test fakes
 * @returns {Promise<number>} The exit code
 */
async function runSetupVerb(argv, io = {}) {
  const env = io.env ?? process.env;
  const stdout = io.stdout ?? process.stdout;
  const stderr = io.stderr ?? process.stderr;
  // A parsed setup must never run inside a bot run, so the bar answers before the parser does.
  const setupBar = setupBarRefusal(argv, env);
  if (setupBar !== null) { stderr.write(`${setupBar}\n`); return 2; }
  const parsed = parseArgs(argv);
  if (parsed.help) { stdout.write(`${USAGE}\n`); return 0; }
  const problem = parsed.error ?? (parsed.verb === 'setup' ? null : 'runSetupVerb takes the setup verb');
  if (problem) { stderr.write(`bots: ${problem}\n`); stderr.write(`${USAGE}\n`); return 2; }
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  // The tree a flag or the config names decides the crate a build uses and the tree the drain job
  // runs from, the same tree bots ui starts the screen from. It is read again at each use, because
  // the config step may write the skilledTree key during this run.
  const treeNow = () => path.resolve(parsed.options['skilled-tree'] || configuredSkilledTree(checkoutRoot) || DEFAULT_SKILLED_TREE);
  const tty = typeof io.tty === 'boolean' ? io.tty : process.stdin.isTTY === true;
  const json = parsed.options.json === true;
  const readLine = io.readLine ?? readTerminalLine;
  const mode = parsed.options.check === true ? 'check' : parsed.options.remove === true ? 'remove' : 'setup';
  try {
    // Stage one checks the runtime this CLI loads, so it reads this file's own tree and never the
    // tree a flag names.
    const bootstrap = require(SETUP_BOOTSTRAP);
    const first = await bootstrap.stageOne({
      mode,
      json,
      tty,
      skilledTree: DEFAULT_SKILLED_TREE,
      checkoutRoot,
      env,
      io: { stdout, stderr, confirm: (commands) => confirmChange(commands, { stdout, stderr, readLine }) },
      seams: io.bootstrap ?? {},
    });
    if (!first.proceed) return first.exit;

    const rt = await loadRuntime();
    const [firstRun, steps, channelSetup] = await Promise.all([runtimeModule('first-run-setup'), runtimeModule('setup-steps'), runtimeModule('channel-setup')]);
    const refused = rt.runner.EXIT_CODES.refused;
    const resolved = firstRun.firstRunIdentity({ checkoutRoot, env });
    if (!resolved.ok) { writeRefusal(stderr, rt, resolved, json); return refused; }
    const config = rt.repoConfig.readRepoConfig(checkoutRoot);
    if (!config.ok) { writeRefusal(stderr, rt, config, json); return refused; }
    const stateRoot = rt.stateRoot.userStateRoot(config.value, env);
    const { identity, write } = resolved.value;
    // With no --as a refused actor is null, so a channel step names what is missing instead of
    // writing an owner nobody answers to.
    const actor = rt.actor.resolveActor({ as: null, env, scheduled: false });
    const terminal = setupTerminal({ env, stdout, stderr, readLine });
    // The job seam is built per call for the same reason, so a drain install reads the tree the
    // config now names.
    const jobsFor = io.jobsFor ?? ((tree) => channelSetup.installerJobs({ checkoutRoot, skilledTree: tree, stateRoot, identity, env }));
    const jobsNow = () => jobsFor(treeNow());
    const options = {
      stateRoot,
      identity,
      writeIdentity: write,
      checkoutRoot,
      get skilledTree() {
        return treeNow();
      },
      configTree: firstRun.configTreeFor(checkoutRoot),
      actor: actor.ok ? actor.value : null,
      io: {
        ...terminal,
        ...(io.runInteractive === undefined ? {} : { runInteractive: io.runInteractive }),
        // A question is answered on the line after it, with echo on, on the stream the yes prompt uses.
        ask: async (question) => {
          stderr.write(question);
          return readLine().replace(/\r+$/, '');
        },
      },
      host: io.host ?? setupHostFor({ env, sleep: io.sleep, fetch: io.fetch }),
      jobs: io.jobs ?? {
        installed: (id) => jobsNow().installed(id),
        present: (id) => jobsNow().present?.(id) === true,
        install: (id, extra) => jobsNow().install(id, extra),
        enable: (id) => jobsNow().enable(id),
        uninstall: (id) => jobsNow().uninstall(id),
      },
      checker: io.checker ?? rt.installer.defaultSeams().checker,
    };
    if (io.channels !== undefined) options.channels = io.channels;

    // A check reads only local state, so it asks nothing, starts nothing and needs no tty.
    if (mode === 'check') {
      const checked = await firstRun.checkFirstRun(options);
      if (!checked.ok) { writeRefusal(stderr, rt, checked, json); return refused; }
      if (json) {
        stdout.write(`${JSON.stringify(checked.value.document)}\n`);
        return checked.value.exit;
      }
      for (const row of checked.value.rows) {
        const detail = row.detail === null ? '' : `: ${row.detail}`;
        stdout.write(`${row.id} ${row.state}${detail}\n`);
      }
      return checked.value.exit;
    }

    // Without a tty the run shows the commands a yes would run and stops before the first write, so
    // a piped or scheduled run can never half set a repository up.
    if (!tty) {
      if (mode === 'remove') {
        stderr.write('bots: setup-needs-tty: nothing changed\n');
        return steps.SETUP_EXIT.needsTty;
      }
      const plan = await firstRun.planFirstRun(options);
      if (!plan.ok) { writeRefusal(stderr, rt, plan, json); return refused; }
      for (const command of plan.value) stdout.write(`  ${command}\n`);
      stderr.write('bots: setup-needs-tty: nothing changed\n');
      return steps.SETUP_EXIT.needsTty;
    }

    const outcome = mode === 'remove' ? await firstRun.removeFirstRun(options) : await firstRun.setupFirstRun(options);
    const detail = outcome.kind !== 'done' && outcome.detail !== null ? `: ${outcome.detail}` : '';
    if (outcome.kind === 'done') {
      if (mode === 'remove') stdout.write('bots: setup removed\n');
    } else if (outcome.kind === 'failed') {
      stderr.write(`bots: setup-step-failed: ${outcome.step}${detail}\n`);
    } else {
      stderr.write(`bots: setup-waiting: ${outcome.step}${detail}\n`);
    }
    return steps.outcomeExit(outcome);
  } catch (error) {
    stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

/**
 * The body of bots intake listen. It binds one provider's webhook listener on the loopback address
 * and writes only to the streams it is given, so a test drives it in process with no terminal.
 *
 * @param {string[]} argv - The arguments after the script name, the intake verb first
 * @param {Object} [io] - Optional env, stderr, signal and port to use in place of the process ones
 * @param {Object} [io.env] - The environment identity and the state root resolve under
 * @param {Object} [io.stderr] - The stream the listener's lines go to
 * @param {AbortSignal} [io.signal] - Stops the listener in place of SIGINT and SIGTERM
 * @param {number} [io.port] - A port only tests pass, 0 lets the system pick
 * @param {Function} [io.fetch] - The fetch the poll sends every request through, so a test serves recorded answers
 * @param {Function} [io.setTimer] - Arms the poll's slot timer in place of setTimeout, so a test fires a slot by hand
 * @returns {Promise<number>} The exit code
 */
async function runIntakeVerb(argv, io = {}) {
  const env = io.env ?? process.env;
  const stderr = io.stderr ?? process.stderr;
  // A bot child must never start a listener, so the bar answers before the parser does.
  const bar = intakeBarRefusal(argv, env);
  if (bar !== null) { stderr.write(`${bar}\n`); return 2; }
  const parsed = parseArgs(argv);
  const problem = parsed.error ?? (parsed.verb === 'intake' ? null : 'runIntakeVerb takes the intake verb');
  if (problem) { stderr.write(`bots: ${problem}\n`); stderr.write(`${USAGE}\n`); return 2; }
  const provider = parsed.args[1];
  const rt = await loadLight([]);
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  // Identity and the state root resolve under the intake job's own environment, so the requests it
  // queues are the ones the drain job reads.
  const resolveEnv = rt.installer.jobEnv({ checkoutRoot, botId: `intake:${provider}`, env });
  const intake = await runtimeModule('event-intake');
  const started = await intake.startIntake({
    provider,
    checkoutRoot,
    port: io.port ?? (parsed.options.port === undefined ? DEFAULT_INTAKE_PORT : Number(parsed.options.port)),
    secretName: parsed.options.secret ?? intake.defaultSecretName(provider),
    env: resolveEnv,
    // The keychain program is looked up in the shell's environment, as the secret verbs look it up.
    secretStore: { env },
    log: (line) => stderr.write(`${line}\n`),
  });
  if (!started.ok) { stderr.write(`${describeRefusal(started)}\n`); return rt.runner.EXIT_CODES.refused; }
  stderr.write(`bots: intake ${provider} listening on ${started.value.host}:${started.value.port}\n`);
  // The poll runs inside this same intake process and only when the install named a team, so a bot never polls and
  // the token never leaves the vault for a file, argv or log line.
  let poller = null;
  if (provider === 'clickup' && parsed.options.team !== undefined) {
    const poll = await runtimeModule('event-poll-clickup');
    poller = poll.startPollSchedule({
      checkoutRoot,
      teamId: parsed.options.team,
      env: resolveEnv,
      secretStore: { env },
      fetch: io.fetch ?? ((url, init) => globalThis.fetch(url, init)),
      ...(io.setTimer !== undefined ? { setTimer: io.setTimer, clearTimer: () => {} } : {}),
      log: (line) => stderr.write(`${line}\n`),
    });
    stderr.write(`bots: intake clickup polls team ${parsed.options.team} on each bot's poll start\n`);
  }
  // The listener runs until the operator stops it: a test passes a signal, and the real CLI waits
  // on the two signals a terminal sends. Whichever listeners were added come off once it stops.
  const removers = [];
  await new Promise((resolve) => {
    const stop = () => resolve();
    if (io.signal !== undefined) {
      io.signal.addEventListener('abort', stop, { once: true });
      removers.push(() => io.signal.removeEventListener('abort', stop));
      if (io.signal.aborted) stop();
      return;
    }
    process.once('SIGINT', stop);
    process.once('SIGTERM', stop);
    removers.push(() => process.removeListener('SIGINT', stop), () => process.removeListener('SIGTERM', stop));
  });
  for (const remove of removers) remove();
  if (poller !== null) poller.stop();
  await started.value.close();
  return 0;
}

// ─────────────────────────────────────────────────────────────────────────────
// 9. SECRET VERBS
// ─────────────────────────────────────────────────────────────────────────────

// The secret verbs read and write the vault under the drain job's environment, the same state root
// the run path resolves, so a value set here is the value a run is given. No line any verb prints
// holds a value: a name, a store and a timestamp are all a listing shows.
function secretVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const [sub, name] = parsed.args;
  if (sub !== 'list' && (!SECRET_NAME_PATTERN.test(name) || name.length > SECRET_NAME_MAX)) {
    process.stderr.write(`bots: secret-name-invalid: ${name} (expected lowercase letters, digits and hyphens, starting with a letter or digit, at most 64 characters)\n`);
    return 2;
  }
  const config = rt.repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    process.stderr.write(`${describeRefusal(config)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const stateRoot = rt.stateRoot.userStateRoot(config.value, resolveEnv);
  const identity = rt.identity.resolveIdentity({ checkoutRoot, config: config.value, env: resolveEnv });
  if (!identity.ok) {
    process.stderr.write(`${describeRefusal(identity)}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const id = identity.value.identity;
  // The keychain program is looked up in the shell's environment, because the operator's PATH is
  // where the program lives and the job's PATH is the bare one launchd hands a fire.
  const storeOptions = { env: process.env };
  if (sub === 'list') {
    const r = rt.secrets.listSecrets(stateRoot, id);
    if (!r.ok) {
      process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
      return 4;
    }
    if (r.value.length === 0) {
      process.stdout.write('bots: no secrets stored\n');
      return 0;
    }
    for (const entry of r.value) {
      process.stdout.write(`${entry.name} ${entry.backend} ${entry.createdAt} ${entry.updatedAt}\n`);
    }
    return 0;
  }
  // The list is a read, so only set and forget make the state folders.
  rt.stateRoot.ensureIdentityState(stateRoot, id);
  if (sub === 'set') {
    // The host is checked before the value is read, so a store that cannot exist costs no prompt.
    if (parsed.options.store === 'keychain' && rt.secrets.hostKeychainProgram(storeOptions) === null) {
      process.stderr.write('bots: --store keychain: no keychain program on this host, use --store file\n');
      return 2;
    }
    const read = readSecretValue(name);
    if (read.refusal !== undefined) {
      process.stderr.write(`${read.refusal}\n`);
      return 2;
    }
    const actor = rt.actor.resolveActor({ as: null, env: process.env, scheduled: false });
    const setBy = actor.ok ? actor.value : null;
    const r = rt.secrets.setSecret({ stateRoot, identity: id, name, value: read.value, store: parsed.options.store, setBy, ...storeOptions });
    if (!r.ok) {
      process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
      return SECRET_USAGE_REASONS.has(r.reason) ? 2 : 4;
    }
    if (r.value.warning !== null) process.stderr.write(`${r.value.warning}\n`);
    process.stdout.write(`bots: secret ${name} stored (${r.value.backend})\n`);
    return 0;
  }
  const r = rt.secrets.forgetSecret({ stateRoot, identity: id, name, ...storeOptions });
  if (!r.ok) {
    process.stderr.write(`bots: ${r.reason}: ${r.detail}\n`);
    return r.reason === 'secret-name-invalid' ? 2 : 4;
  }
  if (r.value.leftover !== null) {
    const { backend, reason } = r.value.leftover;
    process.stderr.write(`bots: secret forget: ${name} left the index, its ${backend} value was not removed (${reason}), run forget again\n`);
    return 1;
  }
  process.stdout.write(r.value.held ? `bots: secret ${name} forgotten\n` : `bots: secret ${name} was not held\n`);
  return 0;
}

// The value is read once, from a prompt with echo off or from one piped line. It is never read from
// an argument, so it never enters the shell's history or another process's argv. Nothing here echoes
// a byte of it, and every refusal names the secret and never the value.
function readSecretValue(name) {
  if (process.stdin.isTTY === true) return readSecretFromPrompt(name);
  return readSecretFromPipe(name);
}

/**
 * Read secret prompt bytes until Enter, end of input or an abort key.
 *
 * @param {() => number | null} nextByte - Reads the next byte or signals end of input.
 * @returns {{ bytes: number[], stopped: boolean }} The bytes read and whether input aborted.
 */
function secretPromptBytes(nextByte) {
  const bytes = [];
  let stopped = false;
  for (;;) {
    const byte = nextByte();
    if (byte === null) {
      stopped = true;
      break;
    }
    if (byte === 0x0d || byte === 0x0a) break;
    if (byte === 0x7f || byte === 0x08) {
      bytes.pop();
      continue;
    }
    // Ctrl+C sends no signal in raw mode, so the byte is the only way out.
    if (byte === 0x03 || byte === 0x04) {
      stopped = true;
      break;
    }
    bytes.push(byte);
  }
  return { bytes, stopped };
}

// A prompt with echo off, read one byte at a time so a backspace can drop a character the terminal
// never shows. The mode is restored in a finally, so a failed read never leaves the terminal raw.
function readSecretFromPrompt(name) {
  const fs = require('node:fs');
  process.stderr.write(`secret value for ${name}: `);
  let bytes = [];
  let stopped = false;
  process.stdin.setRawMode(true);
  try {
    const one = Buffer.alloc(1);
    const nextByte = () => {
      const read = fs.readSync(0, one, 0, 1, null);
      return read === 0 ? null : one[0];
    };
    const result = secretPromptBytes(nextByte);
    bytes = result.bytes;
    stopped = result.stopped;
  } finally {
    process.stdin.setRawMode(false);
    process.stderr.write('\n');
  }
  if (stopped) return { refusal: `bots: secret-no-input: ${name}` };
  return normalizeSecretValue(name, Buffer.from(bytes));
}

// One piped line, so a script can hand over a value without a tty. A read that throws EAGAIN is
// retried after a short pause, because a non-blocking pipe reports an empty buffer that way.
function readSecretFromPipe(name) {
  const fs = require('node:fs');
  const chunks = [];
  let total = 0;
  let ended = false;
  const chunk = Buffer.alloc(4096);
  for (;;) {
    let read;
    try {
      read = fs.readSync(0, chunk, 0, chunk.length, null);
    } catch (error) {
      if (error !== null && typeof error === 'object' && error.code === 'EAGAIN') {
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10);
        continue;
      }
      throw error;
    }
    if (read === 0) {
      ended = true;
      break;
    }
    const slice = chunk.subarray(0, read);
    const newline = slice.indexOf(0x0a);
    if (newline !== -1) {
      chunks.push(Buffer.from(slice.subarray(0, newline)));
      total += newline;
      break;
    }
    chunks.push(Buffer.from(slice));
    total += read;
    if (total >= SECRET_PIPE_MAX_BYTES) {
      return { refusal: `bots: secret-too-long: ${SECRET_PIPE_MAX_BYTES} piped bytes hold no newline` };
    }
  }
  if (ended && total === 0) return { refusal: `bots: secret-no-input: ${name}` };
  return normalizeSecretValue(name, Buffer.concat(chunks));
}

// One trailing carriage return is dropped so a CRLF line reads the same as a bare newline, and the
// surrounding whitespace is trimmed because a pasted value carries it. The length is counted in code
// points, so a multi-byte character counts once.
function normalizeSecretValue(name, bytes) {
  let text = bytes.toString('utf8');
  if (text.endsWith('\r')) text = text.slice(0, -1);
  const value = text.trim();
  if (value === '') return { refusal: `bots: secret-empty: ${name}` };
  if ([...value].length > SECRET_VALUE_MAX_CODE_POINTS) {
    return { refusal: `bots: secret-too-long: the value is longer than ${SECRET_VALUE_MAX_CODE_POINTS} characters` };
  }
  return { value };
}

// ─────────────────────────────────────────────────────────────────────────────
// 10. SCHEDULE VERB
// ─────────────────────────────────────────────────────────────────────────────

function printSteps(steps) {
  for (const { step, status, detail } of steps) {
    process.stdout.write(`  ${step}\t${status === null ? '-' : status}${detail ? `\t${detail}` : ''}\n`);
  }
}

function installerRefusal(rt, result) {
  process.stderr.write(`${describeRefusal(result)}\n`);
  return result.reason === rt.installer.INSTALL_STEP_FAILED ? rt.runner.EXIT_CODES.runFailure : rt.runner.EXIT_CODES.refused;
}

function scheduleVerb(rt, parsed, checkoutRoot, skilledTree) {
  const input = { checkoutRoot, skilledTree, botId: parsed.id };
  if (parsed.args[0] === 'uninstall') {
    const result = rt.installer.uninstallSchedule(input);
    if (!result.ok) return installerRefusal(rt, result);
    const { removed, swept, leftDisabled, steps } = result.value;
    printSteps(steps);
    process.stdout.write(`bots: removed ${removed.join(', ')}\n`);
    if (swept.length > 0) process.stdout.write(`bots: swept orphaned ${swept.join(', ')}\n`);
    for (const label of leftDisabled) process.stdout.write(`bots: ${label} stays in the scheduler's disabled list (harmless with no job file)\n`);
    process.stdout.write('bots: run folders and run records were left in place\n');
    return 0;
  }
  const result = rt.installer.installSchedule({
    ...input,
    fullAccess: parsed.options['full-access'] === true,
    ...(parsed.options.port === undefined ? {} : { port: Number(parsed.options.port) }),
    ...(parsed.options.team === undefined ? {} : { team: parsed.options.team }),
  });
  if (!result.ok) return installerRefusal(rt, result);
  if (result.value.recordedOnly !== undefined) {
    process.stdout.write(`bots: ${parsed.id} has a ${result.value.recordedOnly.triggerKind} trigger, so full access is recorded and no schedule is installed\n`);
    return 0;
  }
  const { labels, plistPaths, hold, loaded, steps, nextFire, check } = result.value;
  printSteps(steps);
  process.stdout.write(`bots: installed ${labels.join(', ')} at ${plistPaths.join(', ')}\n`);
  if (hold !== null) {
    process.stdout.write(`bots: held disabled (${hold}); nothing fires until: bots enable ${parsed.id}\n`);
  } else {
    process.stdout.write(`bots: enabled and ${loaded ? 'loaded' : 'not loaded'}\n`);
  }
  process.stdout.write(`bots: next fire: ${nextFire}\n`);
  process.stdout.write(`bots: check: ${check.status}${check.reasons.length > 0 ? ` (${check.reasons.join(', ')})` : ''}\n`);
  return 0;
}

// The preview reads the definition and the translator and writes nothing, so it never touches
// launchd. The schedule verb as a whole stays refused inside a bot run.
async function schedulePreviewVerb(rt, parsed, checkoutRoot) {
  let definition;
  let cronTranslator;
  let routineModule;
  try {
    [definition, cronTranslator, routineModule] = await Promise.all([
      runtimeModule('definition'),
      runtimeModule('cron-translator'),
      runtimeModule('routine'),
    ]);
  } catch (error) {
    process.stderr.write(`bots: the preview modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  if (parsed.id === 'drain') {
    process.stderr.write('bots: schedule-not-cron: drain has no bot schedule\n');
    return rt.runner.EXIT_CODES.refused;
  }
  const read = definition.readDefinition(rt.runner.definitionPath(checkoutRoot, parsed.id));
  if (!read.ok) {
    process.stderr.write(`bots: read failed: ${parsed.id} BOT.md: ${read.reason}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const trigger = read.value.trigger;
  if (trigger.kind !== 'cron') {
    process.stderr.write(`bots: schedule-not-cron: ${parsed.id} has a ${trigger.kind} start, so it has no schedule to preview\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  // Every cron start of a routine fires the bot's one job, so the preview lists their merged slots.
  const expressions = routineModule.cronExpressions(read.value.routine, trigger);
  const preview = expressions.length > 1 ? cronTranslator.previewCronStarts(expressions) : cronTranslator.previewCron(trigger.expression);
  if (!preview.ok) {
    process.stderr.write(`bots: ${preview.reason}${preview.detail ? `: ${preview.detail}` : ''}\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const phrase = expressions.map((expression) => routineModule.describeStart({ kind: 'cron', expression }) ?? expression.trim()).join(' and ');
  process.stdout.write(`bots: ${parsed.id} fires ${phrase} (${preview.value.expression}) in ${preview.value.zone}\n`);
  for (const slot of preview.value.slots) process.stdout.write(`  ${cronTranslator.formatSlot(slot)}\n`);
  if (preview.value.slots.length < cronTranslator.PREVIEW_SLOT_COUNT) {
    const n = preview.value.slots.length;
    process.stdout.write(n === 0 ? 'bots: no fire time in the next five years\n' : `bots: only ${n} fire time${n === 1 ? '' : 's'} in the next five years\n`);
  }
  return 0;
}

// ─────────────────────────────────────────────────────────────────────────────
// 11. STATUS & SCREEN VERBS
// ─────────────────────────────────────────────────────────────────────────────

// The inbox read resolves the context itself, so a refresh part captures the same refusal line and
// exit code the plain verb prints. It writes only to io, so one process can answer several reads.
async function inboxVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv, io = { stdout: process.stdout, stderr: process.stderr }) {
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(io.stderr, rt, context, parsed.options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  const { items, unreadable, listError } = rt.needsYou.listNeedsYouItems(stateRoot, identity);
  // An inbox that cannot be listed is not an empty inbox: it may hide open items.
  if (listError !== null) {
    io.stderr.write(`bots: read failed: the needs-you folder (${listError}); open items may be hidden\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const all = parsed.options.all === true;
  const shown = items.filter((listing) => listing.state !== 'answered' || all);
  if (parsed.options.json === true) {
    // One document, grouped by state: what still needs a person, then what lapsed,
    // then what was answered. Newest first inside a group, so the top row is the
    // one to act on, and the id breaks a tie so the order never depends on the
    // order the folder was listed.
    const newestFirst = (left, right) => {
      if (left.item.createdAt !== right.item.createdAt) return left.item.createdAt < right.item.createdAt ? 1 : -1;
      if (left.item.id === right.item.id) return 0;
      return left.item.id < right.item.id ? -1 : 1;
    };
    const inState = (state) => shown.filter((listing) => listing.state === state).sort(newestFirst);
    const ordered = [...inState('open'), ...inState('expired'), ...(all ? inState('answered') : [])];
    const payload = ordered.map(({ item, state }) => ({
      id: item.id,
      botId: item.botId,
      kind: item.kind ?? null,
      question: item.question,
      state,
      at: item.createdAt,
      options: item.options,
      createdAt: item.createdAt,
      expiresAt: item.expiresAt,
      answer: item.answer,
      grants: item.grants ?? null,
    }));
    io.stdout.write(`${JSON.stringify({ version: 1, items: payload }, null, 2)}\n`);
  } else {
    if (shown.length === 0 && unreadable.length === 0) {
      io.stdout.write(all ? 'bots: no needs-you items\n' : 'bots: no open or expired needs-you items\n');
      io.stdout.write(`${EMPTY_TEACHING.inbox}\n`);
    }
    for (const { item, state } of shown) {
      // The grant sits after the bot id, so a field search still finds a bot's items and the next one finds a kind's.
      const grant = item.grants ?? null;
      const grantKind = grant === null ? '-' : grant.kind;
      const grantRung = grant === null ? '-' : grant.rung;
      const grantScope = grant === null || grant.scope === null ? '-' : grant.scope;
      io.stdout.write(`${state}\t${item.id}\t${item.botId}\t${grantKind}\t${grantRung}\t${grantScope}\tcreated ${item.createdAt}\texpires ${item.expiresAt}\n`);
      io.stdout.write(`\t${item.question}\n`);
      for (const option of item.options ?? []) io.stdout.write(`\t- ${option}\n`);
      // An answer a standing grant gave names that grant, so the operator can tell it from one they typed.
      if (state === 'answered') io.stdout.write(`\tanswered ${item.answer.answeredAt} by ${item.answer.by ?? '-'} scope ${item.answer.scope}${item.answer.grantId ? ` grant ${item.answer.grantId}` : ''}\n`);
    }
  }
  for (const id of unreadable) io.stderr.write(`bots: read failed: item ${id}\n`);
  return 0;
}

// One process answers several reads for the terminal screen, so the screen draws its panes from one
// spawn instead of one per pane. Each part runs into its own capture, so a part's bytes are the
// bytes its own verb prints, and a part that throws is reported the way the entry point reports one.
async function refreshVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const options = { json: true };
  if (parsed.options.repo !== undefined) options.repo = parsed.options.repo;
  if (parsed.options['skilled-tree'] !== undefined) options['skilled-tree'] = parsed.options['skilled-tree'];
  const part = { ...parsed, options };
  const parts = {};
  const capture = async (name, verb) => {
    let stdout = '';
    let stderr = '';
    const io = {
      stdout: { write: (text) => { stdout += text; return true; } },
      stderr: { write: (text) => { stderr += text; return true; } },
    };
    let code;
    try {
      code = await verb(io);
    } catch (error) {
      code = 1;
      stderr += `bots: ${error instanceof Error ? error.message : String(error)}\n`;
    }
    parts[name] = { code, stdout, stderr };
  };
  await capture('inbox', (io) => inboxVerb(rt, part, checkoutRoot, skilledTree, resolveEnv, io));
  for (const name of parsed.options.with.split(',')) {
    if (name === 'status') await capture('status', (io) => statusVerb(rt, part, checkoutRoot, resolveEnv, io));
    else if (name === 'activity') await capture('activity', (io) => activityVerb(rt, part, checkoutRoot, resolveEnv, io));
    else if (name === 'routines') await capture('routines', (io) => routinesVerb(rt, part, checkoutRoot, skilledTree, resolveEnv, io));
  }
  process.stdout.write(`${JSON.stringify({ version: 1, parts }, null, 2)}\n`);
  return 0;
}

// The status modules are loaded here and nowhere else, so a native SQLite binding
// that fails to load can only break status, never a kill switch such as disable.
async function statusVerb(rt, parsed, checkoutRoot, resolveEnv, io = { stdout: process.stdout, stderr: process.stderr }) {
  const { options } = parsed;
  let status;
  let repoConfig;
  let stateRootModule;
  try {
    [status, repoConfig, stateRootModule] = await Promise.all([runtimeModule('status'), runtimeModule('repo-config'), runtimeModule('state-root')]);
  } catch (error) {
    io.stderr.write(`bots: the status modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    writeRefusal(io.stderr, rt, config, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  // The state root the installed jobs use, resolved under the job's environment like every other verb.
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  const input = { stateRoot, env: process.env, includeRetired: options.all === true };
  const indexFailure = (result) => {
    writeRefusal(io.stderr, rt, result, options.json === true);
    return rt.runner.EXIT_CODES.runFailure;
  };
  if (options.unregister !== undefined) {
    const result = status.unregisterIdentity({ ...input, identity: options.unregister });
    if (!result.ok) return result.reason === 'identity-invalid' ? usageExit(`--unregister takes owner/name: ${options.unregister}`, io.stderr) : indexFailure(result);
    const { identity, createdFile, hidden } = result.value;
    io.stdout.write(
      hidden === null
        ? `bots: ${identity} unregistered: its rows are hidden from status; no status index exists yet, so none were counted; nothing was deleted\n`
        : `bots: ${identity} unregistered: ${hidden} row(s) hidden from status; nothing was deleted\n`,
    );
    if (createdFile) io.stdout.write('bots: no registered-roots file existed, so this wrote the first one\n');
    return 0;
  }
  const info = options.json === true ? io.stderr : io.stdout;
  if (options.rebuild === true) {
    const built = status.rebuildStatusIndex(input);
    if (!built.ok) return indexFailure(built);
    const { runs, items, skipped } = built.value;
    info.write(`bots: rebuilt ${built.value.path}: ${runs} run row(s), ${items} item row(s)\n`);
    for (const file of skipped) io.stderr.write(`bots: ${file} did not read and was left out\n`);
  }
  const report = status.statusReport(input);
  if (!report.ok) return indexFailure(report);
  if (options.json === true) {
    // The checkout's identity and its defined bots travel with the payload, so the terminal
    // screen shows and chats with this repository's bots alone.
    const scope = status.checkoutScope(checkoutRoot, resolveEnv, stateRoot);
    // Open items in other repositories travel as counts only, so no question of theirs draws here.
    const scoped = { ...report.value, checkout: { ...scope, waitingElsewhere: status.waitingElsewhere(report.value.rows, scope.identity) } };
    io.stdout.write(`${JSON.stringify(scoped, null, 2)}\n`);
  } else {
    for (const line of status.formatStatus(report.value)) io.stdout.write(`${line}\n`);
    if (report.value.rows.length === 0) io.stdout.write(`${EMPTY_TEACHING.status}\n`);
  }
  return 0;
}

// The activity read reads the same index status builds, so it loads the status
// modules the same way and formats through the pure activity module, which keeps
// the grouping rules out of this file.
async function activityVerb(rt, parsed, checkoutRoot, resolveEnv, io = { stdout: process.stdout, stderr: process.stderr }) {
  const { options } = parsed;
  let status;
  let repoConfig;
  let stateRootModule;
  let activityModule;
  try {
    [status, repoConfig, stateRootModule, activityModule] = await Promise.all([
      runtimeModule('status'),
      runtimeModule('repo-config'),
      runtimeModule('state-root'),
      runtimeModule('activity'),
    ]);
  } catch (error) {
    io.stderr.write(`bots: the status modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    writeRefusal(io.stderr, rt, config, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  // The state root the installed jobs use, resolved under the job's environment like every other verb.
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  const report = status.activityReport({ stateRoot, env: process.env });
  if (!report.ok) {
    writeRefusal(io.stderr, rt, report, options.json === true);
    return rt.runner.EXIT_CODES.runFailure;
  }
  if (typeof options.explain === 'string') {
    const explained = activityModule.formatExplain(report.value, options.explain);
    if (explained.length === 0) {
      io.stdout.write(`bots: no activity for ${options.explain}\n`);
      return 0;
    }
    for (const line of explained) io.stdout.write(`${line}\n`);
    return 0;
  }
  if (options.json === true) {
    io.stdout.write(`${JSON.stringify(report.value, null, 2)}\n`);
    return 0;
  }
  const lines = activityModule.formatActivity(report.value);
  if (lines.length === 0) {
    io.stdout.write('bots: no activity\n');
    return 0;
  }
  for (const line of lines) io.stdout.write(`${line}\n`);
  return 0;
}

// The run history read is a pure read over the run records, so a bot run may
// call it and no marker refuses it here.
async function runsVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  let runHistory;
  let repoConfig;
  let stateRootModule;
  let contract;
  try {
    [runHistory, repoConfig, stateRootModule, contract] = await Promise.all([
      runtimeModule('run-history'),
      runtimeModule('repo-config'),
      runtimeModule('state-root'),
      runtimeModule('contract'),
    ]);
  } catch (error) {
    process.stderr.write(`bots: the run history modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    writeRefusal(process.stderr, rt, config, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  // The state root the installed jobs use, resolved under the job's environment like every other verb.
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  const history = runHistory.listRunHistory(stateRoot);
  // A record that did not read is named rather than dropped, so a short list never reads as the whole history.
  for (const file of history.skipped) process.stderr.write(`bots: ${file} did not read and was left out\n`);
  if (options.json === true) {
    process.stdout.write(`${JSON.stringify({ version: contract.PAYLOAD_CONTRACT, runs: history.entries, skipped: history.skipped }, null, 2)}\n`);
    return 0;
  }
  if (history.entries.length === 0) {
    process.stdout.write('bots: no runs recorded\n');
    process.stdout.write(`${EMPTY_TEACHING.runs}\n`);
    return 0;
  }
  for (const entry of history.entries) process.stdout.write(`${runHistory.formatRunLine(entry)}\n`);
  return 0;
}

// One run's detail is a read too. Its answer is read back from the run folder and checked again
// against every stored value, so it loads the runner for that check and the rest stays light.
async function runShowVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const { options } = parsed;
  let runHistory;
  let repoConfig;
  let stateRootModule;
  let contract;
  let runner;
  try {
    [runHistory, repoConfig, stateRootModule, contract, runner] = await Promise.all([
      runtimeModule('run-history'),
      runtimeModule('repo-config'),
      runtimeModule('state-root'),
      runtimeModule('contract'),
      runtimeModule('runner'),
    ]);
  } catch (error) {
    process.stderr.write(`bots: the run history modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const config = repoConfig.readRepoConfig(checkoutRoot);
  if (!config.ok) {
    writeRefusal(process.stderr, rt, config, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const stateRoot = stateRootModule.userStateRoot(config.value, resolveEnv);
  // One run is looked up in this checkout's own repository; --all widens it to every identity.
  let scope = null;
  if (options.all !== true) {
    const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree: skilledTreeFor(rt, parsed, checkoutRoot), env: resolveEnv });
    if (!context.ok) {
      writeRefusal(process.stderr, rt, context, options.json === true);
      return rt.runner.EXIT_CODES.refused;
    }
    scope = context.value.identity;
  }
  const record = runHistory.findRunRecord(stateRoot, parsed.id, scope);
  if (record === null) {
    writeRefusal(process.stderr, rt, { ok: false, reason: 'run-unknown', detail: parsed.id }, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const answer = runner.readRunAnswer(stateRoot, record, process.env);
  const detail = runHistory.runDetail(record, answer, keptTreeDiffStat(record));
  if (options.json === true) {
    process.stdout.write(`${JSON.stringify({ version: contract.PAYLOAD_CONTRACT, run: detail }, null, 2)}\n`);
    return 0;
  }
  for (const line of runHistory.formatRunDetail(detail)) process.stdout.write(`${line}\n`);
  return 0;
}

// What changed in a tree a run kept, against the commit it was branched from, or null.
function keptTreeDiffStat(record) {
  const tree = record.evidence.worktree;
  const path = record.evidence.worktreePath;
  if (!tree || tree.disposition !== 'kept' || typeof path !== 'string' || !require('node:fs').existsSync(path)) return null;
  const range = typeof tree.baseCommit === 'string' && tree.baseCommit !== '' ? [tree.baseCommit] : [];
  const diff = spawnSync('git', ['-C', path, 'diff', '--shortstat', ...range], { encoding: 'utf8', timeout: 10000 });
  const text = typeof diff.stdout === 'string' ? diff.stdout.trim() : '';
  return diff.status === 0 ? (text === '' ? 'no changes' : text) : null;
}

// Ending a run is a write on the bot's lease folder, so it runs no form inside a bot run. The verb
// asks the run to end and waits a while for its side file to go, which says the run has closed.
// A run that died can leave its executor child working, holding the bot with nobody to end it, so
// the verb ends that child's group first, the way a timeout would have.
async function stopVerb(rt, parsed, checkoutRoot, resolveEnv) {
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree: skilledTreeFor(rt, parsed, checkoutRoot), env: resolveEnv });
  if (!context.ok) {
    writeRefusal(process.stderr, rt, context, false);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  const control = await runtimeModule('run-control');
  const actor = rt.actor.resolveActor({ env: process.env, scheduled: false });
  const by = actor.ok && actor.value !== null ? actor.value : 'unknown';
  const leftovers = await control.stopLeftoverChildren({ stateRoot, identity, botId: parsed.id });
  for (const leftover of leftovers) {
    process.stdout.write(
      leftover.state === 'ended'
        ? `bots: ${parsed.id} leftover child pid ${leftover.child.pid} of run ${leftover.runId} ended\n`
        : `bots: ${parsed.id} leftover child pid ${leftover.child.pid} of run ${leftover.runId} did not end; it takes no signal from this user\n`,
    );
  }
  const survived = leftovers.some((leftover) => leftover.state !== 'ended');
  const asked = control.requestStop({ stateRoot, identity, botId: parsed.id, by });
  if (!asked.ok) {
    if (leftovers.length > 0) return survived ? rt.runner.EXIT_CODES.runFailure : 0;
    process.stderr.write(`bots: ${asked.reason}: ${parsed.id} has no run in flight\n`);
    return rt.runner.EXIT_CODES.refused;
  }
  const pending = new Set(asked.value.runIds);
  const until = Date.now() + STOP_WAIT_MS;
  while (pending.size > 0 && Date.now() < until) {
    const live = new Set(control.liveRunFiles(stateRoot, identity, parsed.id).map((run) => run.runId));
    for (const runId of [...pending]) {
      if (!live.has(runId)) {
        pending.delete(runId);
        // A run that left before reading the request ended on its own reason, so the record says which.
        process.stdout.write(`${control.stopOutcomeLine(stateRoot, identity, parsed.id, runId)}\n`);
      }
    }
    if (pending.size > 0) await new Promise((resolve) => setTimeout(resolve, 200));
  }
  for (const runId of pending) process.stdout.write(`bots: ${parsed.id} run ${runId} asked to stop; it is still ending\n`);
  return survived ? rt.runner.EXIT_CODES.runFailure : 0;
}

// The routine read loads the definition, routine and routine-state modules
// itself, so a routine that does not read can only break this verb. It reads
// the state root and never creates one: a bot with no state yet is a bot whose
// routine has not run, which is a row and not an error.
async function routinesVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv, io = { stdout: process.stdout, stderr: process.stderr }) {
  const { options } = parsed;
  const fs = require('node:fs');
  let definition;
  let routineModule;
  let routineState;
  let contract;
  let status;
  let slotAccounting;
  try {
    [definition, routineModule, routineState, contract, status, slotAccounting] = await Promise.all([
      runtimeModule('definition'),
      runtimeModule('routine'),
      runtimeModule('routine-state'),
      runtimeModule('contract'),
      runtimeModule('status'),
      runtimeModule('slot-accounting'),
    ]);
  } catch (error) {
    io.stderr.write(`bots: the routine modules did not load: ${error instanceof Error ? error.message : String(error)}\n`);
    return rt.runner.EXIT_CODES.runFailure;
  }
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(io.stderr, rt, context, options.json === true);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  let names;
  try {
    names = fs.readdirSync(path.join(checkoutRoot, 'bots'));
  } catch {
    names = [];
  }
  const botIds = names.filter((name) => fs.existsSync(rt.runner.definitionPath(checkoutRoot, name))).sort();
  const rows = [];
  let readFailed = false;
  const damagedIds = new Set();
  for (const botId of botIds) {
    const read = definition.readDefinition(rt.runner.definitionPath(checkoutRoot, botId));
    if (!read.ok) {
      io.stderr.write(`bots: read failed: ${botId} BOT.md: ${read.reason}\n`);
      readFailed = true;
      continue;
    }
    const routine = read.value.routine;
    if (routine === null) continue;
    // A damaged file reads as every field null, so its row shows the switches
    // alone and never claims an outcome was reached.
    const { state, damaged } = routineState.readRoutineState(stateRoot, identity, botId);
    if (damaged) {
      io.stderr.write(`bots: read failed: routine state ${botId}\n`);
      readFailed = true;
      damagedIds.add(botId);
    }
    const fire = slotAccounting.readLastFire(stateRoot, identity, botId);
    // Only a cron start has a schedule, so every other start has no next fire rather than a guess.
    const next = routine.starts[0]?.kind === 'cron'
      ? status.routineNextFire(stateRoot, identity, botId, new Date(), fire === null ? null : new Date(fire.lastFire.firedAt))
      : null;
    rows.push({
      botId,
      what: routine.what,
      starts: routine.starts.map((start) => ({ ...start, summary: routineModule.describeStart(start) })),
      does: routine.does,
      until: routine.until,
      untilMetAt: state.untilMetAt,
      failureStreak: 0,
      nextFireAt: next === null ? null : next.toISOString(),
      // A last run missing any of its three keys reads as null, so one damaged file never breaks the payload.
      lastRun: state.lastRunId === null || state.lastRunAt === null || state.lastRunOutcome === null ? null : { runId: state.lastRunId, at: state.lastRunAt, outcome: state.lastRunOutcome },
      lastFire: fire === null ? null : fire.lastFire,
      missed: fire === null ? null : fire.missed,
      switch: routineState.routineSwitch(stateRoot, identity, botId, state),
    });
  }
  // The streak of every routine comes from one listing of the records folder.
  const streaks = routineState.failureStreaks(stateRoot, identity, rows.map((row) => row.botId), context.value.config.fatigueThreshold);
  for (const row of rows) row.failureStreak = streaks.get(row.botId) ?? 0;
  if (options.json === true) {
    io.stdout.write(`${JSON.stringify({ version: contract.PAYLOAD_CONTRACT, routines: rows }, null, 2)}\n`);
    return 0;
  }
  // A read that failed is not an empty list, so the empty line is printed only when every read worked.
  if (rows.length === 0) {
    if (!readFailed) {
      io.stdout.write('bots: no routines\n');
      io.stdout.write(`${EMPTY_TEACHING.routines}\n`);
    }
    return 0;
  }
  for (const row of rows) {
    const fields = [row.botId, row.what, row.starts[0].summary ?? '-', row.does, row.until ?? '-', damagedIds.has(row.botId) ? 'unknown' : (row.untilMetAt ?? '-'), row.switch, `streak ${row.failureStreak}`];
    io.stdout.write(`${fields.join('\t')}\n`);
  }
  return 0;
}

// The screen verb loads no runtime, so it reads the skilledTree key straight from the repository
// config. A config that does not read or a key that is not a non-empty string leaves the default,
// because every verb that loads the runtime refuses such a config by name.
function configuredSkilledTree(checkoutRoot) {
  try {
    const raw = JSON.parse(require('node:fs').readFileSync(path.join(checkoutRoot, 'bots', 'config.json'), 'utf8'));
    const tree = raw !== null && typeof raw === 'object' ? raw.skilledTree : undefined;
    return typeof tree === 'string' && tree.trim() !== '' ? path.resolve(checkoutRoot, tree) : undefined;
  } catch {
    return undefined;
  }
}

// The definition checker the workflow check runs. The verb spawns it and keeps the workflow lines,
// so there is one checker and the verb writes nothing.
const WORKFLOW_CHECKER = path.resolve(__dirname, '..', 'skills', 'system-skilled-bots', 'scripts', 'bot-check.cjs');
// The ids a workflow file prints under: its parse line, its step line, its chain line and each
// workflow.<reason>.
const WORKFLOW_LINE = /^(PASS|FAIL|WARN|INFO): (workflow|workflow-steps|workflow-chain|workflow\.[a-z-]+): ([\s\S]*)$/;
const CHECKER_LINE = /^(PASS|FAIL|WARN|INFO): ([\w.-]+): ([\s\S]*)$/;

/**
 * Check the workflow files under bots/ and print only their lines. Exit 0 when none fails, 1 when
 * one fails and 2 when the checker cannot finish, with its own id as the reason.
 *
 * @param {Object} parsed - The parsed arguments
 * @returns {number} The exit code
 */
function workflowVerb(parsed) {
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  const json = parsed.options.json === true;
  const run = spawnSync(process.execPath, [WORKFLOW_CHECKER, checkoutRoot], { encoding: 'utf8', env: process.env });
  const lines = (run.stdout || '').split('\n').filter((line) => line !== '');
  if (run.status !== 0 && run.status !== 1) {
    const last = [...lines].reverse().find((line) => line.startsWith('FAIL: '));
    const match = last === undefined ? null : CHECKER_LINE.exec(last);
    const reason = match === null ? 'checker-error' : match[2];
    const detail = match === null ? (run.error ? run.error.message : `checker exit ${String(run.status)}`) : match[3];
    process.stderr.write(json ? `${JSON.stringify({ version: 1, reason, class: null, detail })}\n` : `bots: ${reason}: ${detail}\n`);
    return 2;
  }
  const findings = lines
    .map((line) => WORKFLOW_LINE.exec(line))
    .filter((match) => match !== null)
    .map((match) => ({ status: match[1], id: match[2], message: match[3] }));
  if (json) {
    process.stdout.write(`${JSON.stringify({ version: 1, findings }, null, 2)}\n`);
  } else if (findings.length === 0) {
    process.stdout.write('INFO: workflow: no bots/<workflow-id>.workflow.yaml file to check\n');
  } else {
    for (const finding of findings) process.stdout.write(`${finding.status}: ${finding.id}: ${finding.message}\n`);
  }
  return findings.some((finding) => finding.status === 'FAIL') ? 1 : 0;
}

/**
 * Approve one workflow file by its sha256 under the state root, so the drain follows its chain
 * until the file changes. The state root and identity resolve under the drain job's environment,
 * the same one the drain reads the approval from.
 *
 * @param {Object} rt - The loaded runtime
 * @param {Object} parsed - The parsed arguments
 * @param {string} checkoutRoot - The repository the workflow file is read from
 * @param {string} skilledTree - The Skilled tree the runtime resolves under
 * @param {Object} resolveEnv - The environment the drain job runs with
 * @returns {number} The exit code
 */
function workflowApproveVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) {
  const json = parsed.options.json === true;
  const context = rt.runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(process.stderr, rt, context, json);
    return rt.runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;
  const workflowId = parsed.args[1];
  const result = rt.installer.approveWorkflow({ stateRoot, identity, checkoutRoot, workflowId });
  if (!result.ok) {
    writeRefusal(process.stderr, rt, result, json);
    return rt.runner.EXIT_CODES.refused;
  }
  const { digest } = result.value;
  process.stdout.write(json ? `${JSON.stringify({ version: 1, workflowId, digest })}\n` : `bots: approved workflow ${workflowId} ${digest}\n`);
  return 0;
}

/**
 * Offer to build the screen when its binary is missing, at a terminal only.
 *
 * The build is the command bots setup offers, so one typed yes builds it here too. Inside a bot run
 * or without a tty nothing is offered, because nobody there can answer, and the caller keeps its
 * ui-not-built refusal. A cargo that is not on PATH leaves no build to offer.
 *
 * @param {Object} io - The binary and manifest paths, the env, the tty flag, the streams, the reader and the runner
 * @returns {boolean} True only when the build ran, exited 0 and left the binary in place
 */
function uiBuildOffer(io) {
  if (isBotChild(io.env) || io.tty !== true) return false;
  const { findOnPath } = require(SETUP_BOOTSTRAP);
  const cargo = findOnPath('cargo', io.env);
  if (cargo === null) return false;
  const command = `cargo build --release --locked --manifest-path ${io.manifest}`;
  if (!confirmChange([command], { stdout: io.stdout, stderr: io.stderr, readLine: io.readLine ?? readTerminalLine })) return false;
  // The build takes minutes and prints its progress, so it runs attached to the terminal.
  const run = io.run ?? ((argv) => spawnSync(argv[0], argv.slice(1), { stdio: 'inherit', env: io.env }).status);
  const status = run([cargo, 'build', '--release', '--locked', '--manifest-path', io.manifest]);
  return status === 0 && require('node:fs').existsSync(io.bin);
}

// Where a release of the prebuilt screen lives: one tag per payload contract, so a download can
// never fetch a binary built for another contract. BOTS_UI_RELEASE_URL names a mirror or, for a
// test, a folder on disk.
const UI_RELEASE_REPO = 'MichelKerkmeester/skilled-agent-harness_spec-driven-loops';
const UI_RELEASE_BASE = `https://github.com/${UI_RELEASE_REPO}/releases/download`;
// Only a binary this workflow built and attested from the main branch is installed.
const UI_RELEASE_SIGNER = `${UI_RELEASE_REPO}/.github/workflows/bots-ui-release.yml`;
const UI_RELEASE_REF = 'refs/heads/main';

/**
 * Download the prebuilt screen after one typed yes, at a terminal only.
 *
 * The release script fetches the manifest and this machine's binary, and installs the binary at
 * the path the verb starts only when the release speaks this CLI's contract, its SHA-256 matches
 * the manifest, which catches corruption, and gh attestation verify ties it to a build of the
 * release workflow, which the manifest alone cannot. A no, a missing terminal, a bot run, a
 * machine no release carries, a missing gh or a failed attestation installs nothing.
 *
 * @param {Object} io - The binary path, the env, the tty flag, the machine, the contract, the release base, the streams, the reader and, for tests, the attestation check or the gh path
 * @returns {Promise<number>} 0 once the verified binary is in place, 4 on any refusal
 */
async function uiDownloadOffer(io) {
  const release = require(path.join(__dirname, '..', 'skills', 'system-skilled-bots', 'scripts', 'bots-ui-release.cjs'));
  const refuse = (reason, detail) => {
    io.stderr.write(`bots: ${reason}: ${detail}\n`);
    return 4;
  };
  if (isBotChild(io.env)) return refuse('ui-download-needs-terminal', 'a bot run cannot answer the typed yes; nothing downloaded');
  if (io.tty !== true) return refuse('ui-download-needs-terminal', 'run bots ui --download at a terminal, where you can type yes; nothing downloaded');
  const target = release.releaseTarget(io.platform, io.arch);
  if (target === null) return refuse('ui-release-target-missing', `no prebuilt screen for ${io.platform} ${io.arch}; build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml`);
  const base = io.base;
  const commands = [
    `download ${base}/${release.MANIFEST_NAME} and ${base}/${release.assetName(target)}`,
    `check its SHA-256 against the manifest and its contract against ${io.contract}`,
    `check its build attestation with gh attestation verify --repo ${UI_RELEASE_REPO} --signer-workflow ${UI_RELEASE_SIGNER} --source-ref ${UI_RELEASE_REF}`,
    `install it at ${io.bin}`,
  ];
  if (!confirmChange(commands, { stdout: io.stdout, stderr: io.stderr, readLine: io.readLine ?? readTerminalLine })) {
    return refuse('ui-download-declined', 'nothing downloaded');
  }
  const attest = typeof io.attest === 'function' ? io.attest : release.ghAttestationVerifier({ repo: UI_RELEASE_REPO, signerWorkflow: UI_RELEASE_SIGNER, sourceRef: UI_RELEASE_REF, gh: io.gh });
  const done = await release.downloadAndVerify({ base, target, contract: io.contract, dest: io.bin, attest });
  if (!done.ok) return refuse(done.reason, `${done.detail}; nothing installed`);
  io.stdout.write(`bots: bots-ui ${done.value.version} (contract ${io.contract}, ${target}) verified sha256 ${done.value.sha256}, installed at ${done.value.path}\n`);
  return 0;
}

/**
 * Carry out the window plan the runtime's ui-window module made.
 *
 * A window opens as a detached child with no shell, so this process can exit while the screen
 * stays up, and the marker in its env keeps the bots ui inside the window in place. Nothing says
 * a window opened until the child has started, and for a launcher until it has exited 0, because
 * a launcher that macOS refuses, such as osascript without the Automation permission, exits
 * non-zero with no window. A named terminal that is not installed is a usage error that names
 * the ones found.
 *
 * @param {Object} io - The plan, the env the window inherits, the spawn and the error stream
 * @returns {Promise<number|null>} 0 once a window opened, 1 when it did not, 2 for a missing
 *   terminal, null to run in place
 */
async function uiOpenWindow(io) {
  const { plan } = io;
  if (plan.kind === 'in-place') return null;
  if (plan.kind === 'not-installed') {
    const found = plan.found.length === 0 ? 'no terminal' : plan.found.join(', ');
    io.stderr.write(`bots: ui-terminal-missing: ${plan.terminal} is not installed; found ${found}\n`);
    return 2;
  }
  const child = io.spawn(plan.argv[0], plan.argv.slice(1), {
    detached: true,
    stdio: ['ignore', 'ignore', plan.launcher ? 'pipe' : 'ignore'],
    env: { ...io.env, BOTS_UI_WINDOW: '1' },
  });
  let said = '';
  if (plan.launcher) child.stderr.on('data', (chunk) => { said += chunk.toString(); });
  // The exit is listened for before the start is awaited, so a launcher that exits at once is
  // not missed.
  const exited = new Promise((resolve) => child.once('exit', (exitCode) => resolve(exitCode)));
  const started = await new Promise((resolve) => {
    child.once('error', (error) => resolve(error));
    child.once('spawn', () => resolve(null));
  });
  if (started !== null) {
    io.stderr.write(`bots: ui-window-failed: ${plan.terminal} did not start: ${started.message}\n`);
    return 1;
  }
  if (plan.launcher) {
    const code = await exited;
    if (code !== 0) {
      const reason = said.trim().split('\n')[0];
      io.stderr.write(`bots: ui-window-failed: ${plan.terminal} did not open a window: ${plan.argv[0]} exited ${code}${reason === '' ? '' : `: ${reason}`}\n`);
      return 1;
    }
  }
  child.unref();
  return 0;
}

// The screen is a separate binary, so this verb resolves it, refuses when it is
// missing or speaks another payload contract, and only then hands over the
// terminal. It never loads the runtime: a screen that cannot start must not
// depend on the modules a run needs. The one runtime module it reads, the window
// pick, needs only Node's own modules.
async function uiVerb(parsed) {
  const fs = require('node:fs');
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  const skilledTree = path.resolve(parsed.options['skilled-tree'] || configuredSkilledTree(checkoutRoot) || DEFAULT_SKILLED_TREE);
  // A test seam only: the shipped path resolves the binary from the skilled tree.
  const override = process.env.BOTS_UI_BIN;
  let bin;
  if (typeof override === 'string' && override !== '') {
    bin = path.resolve(override);
  } else {
    const crateDir = path.join(skilledTree, '.skilled', 'skills', 'system-skilled-bots', 'runtime', 'bots-tui');
    if (!fs.existsSync(crateDir)) {
      process.stderr.write(`bots: ui-unavailable: no .skilled/skills/system-skilled-bots/runtime/bots-tui in ${skilledTree}. The screen ships only in a source checkout, so build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data\n`);
      return 4;
    }
    bin = path.join(crateDir, 'target', 'release', 'bots-ui');
    if (parsed.options.download === true) {
      const releaseBase = process.env.BOTS_UI_RELEASE_URL;
      return uiDownloadOffer({
        bin,
        env: process.env,
        tty: process.stdin.isTTY === true,
        platform: process.platform,
        arch: process.arch,
        contract: await readPayloadContract(),
        base: typeof releaseBase === 'string' && releaseBase !== '' ? releaseBase : `${UI_RELEASE_BASE}/bots-ui-contract-${await readPayloadContract()}`,
        stdout: process.stdout,
        stderr: process.stderr,
      });
    }
    if (!fs.existsSync(bin)) {
      const built = uiBuildOffer({
        bin,
        manifest: path.join(crateDir, 'Cargo.toml'),
        env: process.env,
        tty: process.stdin.isTTY === true,
        stdout: process.stdout,
        stderr: process.stderr,
      });
      if (!built) {
        process.stderr.write(`bots: ui-not-built: no bots-ui binary at ${bin}. Build it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml, or on macOS download the checked release with bots ui --download. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data\n`);
        return 4;
      }
    }
  }
  const contract = await readPayloadContract();
  const version = spawnSync(bin, ['--version'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 10000 });
  const firstLine = typeof version.stdout === 'string' ? version.stdout.split('\n')[0] : '';
  const match = /\scontract (\d+)\s*$/.exec(firstLine);
  const speaks = version.error !== undefined || firstLine === '' || match === null ? 'unknown' : match[1];
  if (speaks !== String(contract)) {
    process.stderr.write(`bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml\n`);
    return 4;
  }
  // The flags this command line chose, which a window's own bots ui is given again.
  const chosen = [];
  if (parsed.options.ascii === true) chosen.push('--ascii');
  if (parsed.options.bell === true) chosen.push('--bell');
  if (parsed.options['bell-failed'] === true) chosen.push('--bell-failed');
  // The screen captures the mouse by default, so only the way out travels; `--mouse` is the
  // default already and is accepted for the scripts that still pass it.
  if (parsed.options['no-mouse'] === true) chosen.push('--no-mouse');
  if (parsed.options['no-motion'] === true) chosen.push('--no-motion');
  if (typeof parsed.options.theme === 'string') chosen.push('--theme', parsed.options.theme);
  if (parsed.options.terminal !== 'here') {
    registerLoader();
    const { planWindow } = await runtimeModule('ui-window');
    const plan = planWindow({
      platform: process.platform,
      env: process.env,
      stdinTty: process.stdin.isTTY === true,
      stdoutTty: process.stdout.isTTY === true,
      terminal: parsed.options.terminal,
      home: require('node:os').homedir(),
      exists: (target) => fs.existsSync(target),
      inner: [process.execPath, __filename, 'ui', '--repo', checkoutRoot, '--skilled-tree', skilledTree, ...chosen],
    });
    const opened = await uiOpenWindow({ plan, env: process.env, spawn: require('node:child_process').spawn, stderr: process.stderr });
    if (opened !== null) {
      if (opened === 0) process.stdout.write(`bots: opened the screen in a new ${plan.terminal} window\n`);
      return opened;
    }
  }
  // The binary reads NO_COLOR and TERM itself as well, and the flags carry the
  // choices made on this command line.
  const args = ['--repo', checkoutRoot, '--skilled-tree', skilledTree];
  const noColor = process.env.NO_COLOR;
  if (typeof noColor === 'string' && noColor !== '') args.push('--mono');
  args.push(...chosen);
  if (parsed.options['nerd-font'] === true) args.push('--nerd-font');
  const run = spawnSync(bin, args, { stdio: 'inherit' });
  if (run.error) {
    process.stderr.write(`bots: ui did not start: ${run.error.message}\n`);
    return 1;
  }
  if (run.signal) return 128 + require('node:os').constants.signals[run.signal];
  return run.status;
}

// ─────────────────────────────────────────────────────────────────────────────
// 12. MAIN
// ─────────────────────────────────────────────────────────────────────────────

function describeOutcome(id, outcome) {
  switch (outcome.kind) {
    case 'completed':
      return `bots: ${id} run ${outcome.runId} completed`;
    case 'failed':
      return `bots: ${id} run ${outcome.runId} failed: ${outcome.reason} (class ${outcome.class ?? 'none'})`;
    case 'awaiting-decision':
      return `bots: ${id} run ${outcome.runId} is waiting on a decision: item ${outcome.itemId}. See bots inbox.`;
    case 'refused': {
      if (outcome.cause === 'identity-unknown' || outcome.cause === 'identity-mismatch' || (outcome.cause === 'run-folder-refused' && outcome.detail === 'skilled-tree-is-worktree')) {
        return describeRefusal({ reason: outcome.cause, detail: outcome.detail });
      }
      const detail = outcome.detail ? `: ${outcome.detail}` : '';
      return `bots: ${id} refused before dispatch (${outcome.cause})${detail}`;
    }
    default:
      return `bots: ${id} ended`;
  }
}

async function main(argv) {
  // The setup bar runs before the parser, so no form of it is measured against usage first.
  const setupBar = setupBarRefusal(argv, process.env);
  if (setupBar !== null) {
    process.stderr.write(`${setupBar}\n`);
    return 2;
  }
  // The intake bar runs here too, so no form of it is measured against usage first.
  const intakeBar = intakeBarRefusal(argv, process.env);
  if (intakeBar !== null) {
    process.stderr.write(`${intakeBar}\n`);
    return 2;
  }
  // The workflow bar runs here too, so no form of approve is measured against usage first.
  const workflowBar = workflowBarRefusal(argv, process.env);
  if (workflowBar !== null) {
    process.stderr.write(`${workflowBar}\n`);
    return 2;
  }
  // The grants bar runs here too, so no form of list or revoke is measured against usage first.
  const grantsBar = grantsBarRefusal(argv, process.env);
  if (grantsBar !== null) {
    process.stderr.write(`${grantsBar}\n`);
    return 2;
  }
  const parsed = parseArgs(argv);
  if (parsed.help) {
    process.stdout.write(`${USAGE}\n`);
    return 0;
  }
  if (parsed.error) return usageExit(parsed.error);
  // A refresh answers several reads from one process, so it needs the machine form and no --all.
  if (parsed.options.with !== undefined) {
    const problem = checkWith(parsed);
    if (problem) return usageExit(problem);
  }
  // The screen starts a separate binary and reads no bot state, so it runs before
  // the child refusals and before the runtime loads.
  if (parsed.verb === 'ui') return uiVerb(parsed);
  // Setup's first stage needs no installed package, so it runs before the runtime loads, as ui does.
  if (parsed.verb === 'setup') return runSetupVerb(argv);
  // The workflow check spawns the checker and only reads, so it stays open inside a bot run.
  if (parsed.verb === 'workflow' && parsed.args[0] === 'check') return workflowVerb(parsed);
  if (parsed.verb === 'channel') return runChannelVerb(argv, CHANNEL_TRANSPORTS);
  if (parsed.verb === 'intake') return runIntakeVerb(argv);
  if (parsed.verb === 'remember') {
    const problem = checkRemember(parsed);
    if (problem) return usageExit(problem);
    // The write forms run no write inside a bot run: a child that appended a fact would write a
    // line every later prompt reads as one an operator confirmed. --list is a read and stays open.
    const writes = parsed.options.list !== true;
    if (writes && isBotChild(process.env)) {
      process.stderr.write('bots: child-write-refused: remember runs no write inside a bot run\n');
      return 2;
    }
  }
  // A chat send appends a message under the operator's name and queues a run, and a reset, a delete
  // and a prune remove files, so none runs inside a bot run. --transcript, --list and --search are
  // reads and stay open.
  if (parsed.verb === 'chat' && parsed.options.transcript !== true && parsed.options.list !== true && parsed.options.search === undefined && isBotChild(process.env)) {
    process.stderr.write('bots: child-write-refused: chat runs no write inside a bot run\n');
    return 2;
  }
  if (parsed.verb === 'chat' && typeof parsed.options.message === 'string') process.on('SIGTERM', onEarlyChatStop);
  // One run's detail prints a bot's answer, which may come from another repository's bot, so a bot
  // run may list runs but never open one.
  if (parsed.verb === 'runs' && parsed.args[0] === 'show' && isBotChild(process.env)) {
    process.stderr.write('bots: child-read-refused: runs show prints run answers and runs no form inside a bot run\n');
    return 2;
  }
  // --unregister and --rebuild rewrite the status index, so they run no write inside a bot run.
  // Plain status, --json and --all are reads and stay open.
  if (parsed.verb === 'status' && (parsed.options.unregister !== undefined || parsed.options.rebuild === true) && isBotChild(process.env)) {
    process.stderr.write('bots: child-write-refused: status runs no write inside a bot run\n');
    return 2;
  }
  // The run-marker refusal for every verb whose every form writes belongs here, before any runtime
  // work, so a bot's own child cannot answer, run, approve, schedule or queue work for any bot.
  if (CHILD_REFUSED_VERBS.has(parsed.verb) && isBotChild(process.env)) {
    process.stderr.write('bots: child-write-refused\n');
    return 2;
  }
  // A bot child that set a secret could replace the value another bot is given, so the secret group
  // writes nothing inside a bot run. Listing is a read and stays open.
  if (parsed.verb === 'secret' && parsed.args[0] !== 'list' && isBotChild(process.env)) {
    process.stderr.write('bots: child-write-refused: secret runs no write inside a bot run\n');
    return 2;
  }
  if (parsed.verb === 'run' && parsed.options['schedule-index'] !== undefined && process.env[SCHEDULED_FIRE_ENV] !== '1') {
    return usageExit('--schedule-index is passed only by the installed schedule; run the bot without it');
  }
  if (parsed.verb === 'answer' || parsed.verb === 'run' || parsed.verb === 'remember') {
    const actorProblem = checkActorOptions(parsed);
    if (actorProblem) return usageExit(actorProblem.message);
  }
  if (parsed.verb === 'schedule' && parsed.args[0] === 'uninstall' && parsed.options['full-access'] === true) {
    return usageExit('schedule uninstall takes no --full-access');
  }
  if (parsed.verb === 'schedule' && parsed.args[0] === 'install' && parsed.options['full-access'] === true && process.stdin.isTTY !== true) {
    return usageExit('--full-access needs a tty');
  }

  // A drain reads the queue folders before it decides whether a pass has anything to do, so it loads
  // the queue beside the context instead of the whole runtime.
  const light = parsed.verb === 'drain' ? [['queue', 'request-queue']] : LIGHT_VERBS.get(parsed.verb);
  const rt = light !== undefined ? await loadLight(light) : await loadRuntime();
  const { runner, switches } = rt;
  const checkoutRoot = checkoutRootFrom(parsed.options.repo);
  const skilledTree = skilledTreeFor(rt, parsed, checkoutRoot);

  // Jobs carry state root and identity together so their pins keep resolving their state after checkout config changes.
  const hasInstalledJobPins = Boolean(process.env[PINNED_IDENTITY_ENV]?.trim() && process.env[PINNED_STATE_ROOT_ENV]?.trim());
  if (!hasInstalledJobPins) {
    const shellIdentity = runner.checkShellIdentity(checkoutRoot, process.env);
    if (!shellIdentity.ok && shellIdentity.reason === 'identity-mismatch') {
      writeRefusal(process.stderr, rt, shellIdentity, parsed.options.json === true);
      return runner.EXIT_CODES.refused;
    }
  }

  // Install compares what the shell and the job's environment resolve, and refuses when they differ.
  if (parsed.verb === 'schedule' && parsed.args[0] === 'preview') return schedulePreviewVerb(rt, parsed, checkoutRoot);
  if (parsed.verb === 'schedule') return scheduleVerb(rt, parsed, checkoutRoot, skilledTree);
  // Every other verb resolves identity and the state root under the environment launchd gives the
  // job, never the shell's, so the switches it writes, the records it reads and the requests it
  // queues are the ones the jobs see. A verb on one bot reads that bot's job first; the rest read
  // the drain job's, which consumes the queue. A run still executes under the shell's environment.
  const resolveEnv = rt.installer.jobEnv({ checkoutRoot, botId: ON_ONE_BOT.has(parsed.verb) ? parsed.id : rt.installer.DRAIN_ID });
  const env = process.env;
  if (parsed.verb === 'workflow') return workflowApproveVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'enqueue') return enqueueVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'drain') return drainVerb(rt, checkoutRoot, skilledTree, parsed.options.scheduled === true, resolveEnv);
  if (parsed.verb === 'answer') return answerVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'grants') return grantsVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'skill') return skillVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'remember') return rememberVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'secret') return secretVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'inbox') return parsed.options.with === undefined ? inboxVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv) : refreshVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'status') return statusVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'activity') return activityVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'routines') return routinesVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);
  if (parsed.verb === 'runs') return parsed.args[0] === 'show' ? runShowVerb(rt, parsed, checkoutRoot, resolveEnv) : runsVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'stop') return stopVerb(rt, parsed, checkoutRoot, resolveEnv);
  if (parsed.verb === 'chat') return chatVerb(rt, parsed, checkoutRoot, skilledTree, resolveEnv);

  if (parsed.verb === 'run') {
    const index = parsed.options['schedule-index'];
    const request = index === undefined ? undefined : { kind: 'scheduled', scheduleIndex: Number(index) };
    // launchd starts the job with a bare PATH, so a fire takes the executor path pinned at install.
    const runEnv = request ? rt.installer.scheduledRunEnv({ checkoutRoot, botId: parsed.id, env }) : env;
    const outcome = await runner.runBot({
      checkoutRoot,
      skilledTree,
      botId: parsed.id,
      env: runEnv,
      resolveEnv,
      actor: parsed.options.as === undefined ? undefined : parsed.options.as.trim(),
      ...(request ? { request } : {}),
    });
    const line = describeOutcome(parsed.id, outcome);
    (outcome.kind === 'completed' || outcome.kind === 'awaiting-decision' ? process.stdout : process.stderr).write(`${line}\n`);
    return runner.exitCodeFor(outcome);
  }

  const context = runner.resolveBotContext({ checkoutRoot, skilledTree, env: resolveEnv });
  if (!context.ok) {
    writeRefusal(process.stderr, rt, context, parsed.options.json === true);
    return runner.EXIT_CODES.refused;
  }
  const { stateRoot, identity } = context.value;

  // The drain job, a channel listener's job and a service job have no bot definition, so enable and disable act on the job alone.
  const isJobOnly = !rt.installer.isBotId(parsed.id);
  if ((parsed.verb === 'enable' || parsed.verb === 'disable') && isJobOnly) {
    const result = parsed.verb === 'enable'
      ? rt.installer.enableSchedule({ checkoutRoot, skilledTree, botId: parsed.id, env })
      : rt.installer.disableSchedule({ checkoutRoot, botId: parsed.id, env });
    if (!result.ok) return installerRefusal(rt, result);
    if (!result.value.installed) {
      process.stderr.write(`bots: no ${parsed.id} job is installed; run bots schedule install ${parsed.id}\n`);
      return runner.EXIT_CODES.refused;
    }
    printSteps(result.value.steps);
    process.stdout.write(`bots: ${parsed.id} ${parsed.verb}d\n`);
    return 0;
  }
  if (!require('node:fs').existsSync(runner.definitionPath(checkoutRoot, parsed.id))) {
    process.stderr.write(`bots: no bot ${parsed.id} at ${runner.definitionPath(checkoutRoot, parsed.id)}\n`);
    if (parsed.verb !== 'disable') return runner.EXIT_CODES.refused;
    // A schedule can outlive its definition, and stopping it must not depend on the file
    // that is gone: only the run-layer switch, which names a bot, is skipped.
    const scheduled = rt.installer.disableSchedule({ checkoutRoot, botId: parsed.id, env });
    if (!scheduled.ok) return installerRefusal(rt, scheduled);
    printSteps(scheduled.value.steps);
    if (!scheduled.value.installed) return runner.EXIT_CODES.refused;
    process.stdout.write(`bots: ${parsed.id} schedule disabled; no run-layer switch was set\n`);
    return 0;
  }
  const kind = parsed.verb === 'disable' || parsed.verb === 'enable' ? 'disabled' : 'paused';
  const set = parsed.verb === 'disable' || parsed.verb === 'pause';
  // An installed schedule is checked again before it may fire, so a failed
  // check leaves the run-layer switch set as well.
  if (parsed.verb === 'enable') {
    const scheduled = rt.installer.enableSchedule({ checkoutRoot, skilledTree, botId: parsed.id, env });
    if (!scheduled.ok) return installerRefusal(rt, scheduled);
    printSteps(scheduled.value.steps);
    if (!scheduled.value.installed) noScheduleWarning(parsed.id);
    // The notice first, then the streak restart, then the switches: a stop
    // between them leaves the bot still stopped, and the restart lands before
    // the switch clears so the old failures are never counted again.
    const routineState = await runtimeModule('routine-state');
    const { state } = routineState.readRoutineState(stateRoot, identity, parsed.id);
    if (state.fatigueItemId !== null) {
      const answered = rt.answer.answerItem({
        checkoutRoot,
        itemId: state.fatigueItemId,
        text: 'enabled',
        env: process.env,
        resolveEnv,
        surface: 'terminal',
        resume: false,
      });
      if (!answered.ok && answered.reason !== 'item-expired' && answered.reason !== 'item-unknown') {
        process.stderr.write(`${describeRefusal(answered)}\n`);
        return runner.EXIT_CODES.refused;
      }
      if (!answered.ok) process.stderr.write(`bots: item ${state.fatigueItemId} expired; not answered\n`);
    }
    const enabled = routineState.recordEnable(stateRoot, identity, parsed.id);
    if (!enabled.ok) {
      process.stderr.write(`${describeRefusal(enabled)}\n`);
      return runner.EXIT_CODES.refused;
    }
  }
  const result = set
    ? switches.setSwitch(stateRoot, identity, parsed.id, kind)
    : switches.clearSwitch(stateRoot, identity, parsed.id, kind);
  if (!result.ok) {
    process.stderr.write(`${describeRefusal(result)}\n`);
    return runner.EXIT_CODES.refused;
  }
  process.stdout.write(`bots: ${parsed.id} ${set ? kind : `no longer ${kind}`}\n`);
  if (parsed.verb === 'enable') {
    const cleared = switches.clearSwitch(stateRoot, identity, parsed.id, 'completed');
    if (!cleared.ok) {
      process.stderr.write(`${describeRefusal(cleared)}\n`);
      return runner.EXIT_CODES.refused;
    }
  }
  // The run-layer switch is already set, so a scheduler step that fails still leaves the bot stopped.
  if (parsed.verb === 'disable') {
    const scheduled = rt.installer.disableSchedule({ checkoutRoot, botId: parsed.id, env });
    if (!scheduled.ok) return installerRefusal(rt, scheduled);
    printSteps(scheduled.value.steps);
    if (!scheduled.value.installed) noScheduleWarning(parsed.id);
  }
  return 0;
}

// A bot with no schedule is still stopped by the run-layer switch, so the verb
// succeeds; the warning says the scheduler had nothing to stop, so a schedule
// installed under another state root is never taken for stopped in silence.
function noScheduleWarning(id) {
  process.stderr.write(`bots: warning: no installed schedule found for ${id}; only the run-layer switch applies. If a schedule should exist, check bots/config.json stateRoot and XDG_STATE_HOME\n`);
}

// ─────────────────────────────────────────────────────────────────────────────
// 13. ENTRY POINT
// ─────────────────────────────────────────────────────────────────────────────

if (require.main === module) {
  main(process.argv.slice(2)).then(
    (code) => {
      process.exitCode = code;
    },
    (error) => {
      process.stderr.write(`bots: ${error instanceof Error ? error.message : String(error)}\n`);
      process.exitCode = 1;
    },
  );
}

// ─────────────────────────────────────────────────────────────────────────────
// 14. EXPORTS
// ─────────────────────────────────────────────────────────────────────────────

module.exports = { parseArgs, VERB_SPECS, USAGE, chatOpeningLine, runChannelVerb, runSetupVerb, uiBuildOffer, uiDownloadOffer, uiOpenWindow, CHANNEL_TRANSPORTS, setupBarRefusal, confirmChange, runIntakeVerb, intakeBarRefusal, grantsBarRefusal, DEFAULT_INTAKE_PORT, INTAKE_PROVIDERS, secretPromptBytes, describeOutcome };
