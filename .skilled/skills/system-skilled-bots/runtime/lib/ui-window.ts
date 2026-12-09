// ───────────────────────────────────────────────────────────────────
// MODULE: UI Window (where the terminal screen opens and with which argv)
// ───────────────────────────────────────────────────────────────────
//
// `bots ui` draws the screen in the terminal it was started in, whatever that
// terminal is, so the operator keeps the app, font and layout they chose. A
// terminal app cannot pick its own font, so the Nerd Font icons there follow
// `--nerd-font`. A new window opens only when `--terminal` names a terminal,
// which the window starts in JetBrainsMono Nerd Font. The decision is pure: it
// reads the platform, the env, the TTYs and a file probe, so a test drives every
// case without opening a window. Each argv is a list of words for a spawn with
// no shell, and the flags follow each terminal's own docs. Where there is no
// desktop to open a window on, a named terminal runs in place too.

import { join } from 'node:path';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The terminals a window can open in, in the order a not-installed refusal lists the ones found. */
export const TERMINALS = ['ghostty', 'wezterm', 'kitty', 'terminal'] as const;

/** One terminal a window can open in. */
export type TerminalName = (typeof TERMINALS)[number];

/** Every value `--terminal` takes: a terminal, or `here` for the current one. */
export const TERMINAL_CHOICES: readonly string[] = [...TERMINALS, 'here'];

/** Set in the window's env, so the `bots ui` inside it runs in place instead of opening another. */
export const WINDOW_MARKER = 'BOTS_UI_WINDOW';

/**
 * The variables a Launch Services window takes from the caller: PATH, because the screen runs
 * `node` and the executor CLIs by name, then the state root and the screen's own settings. The
 * terminal's identity, TERM and the like, comes from the new window and is never carried.
 */
const CARRIED_ENV = ['PATH', 'SKILLED_BOTS_STATE_ROOT', 'XDG_STATE_HOME', 'NO_COLOR', 'BOTS_NO_MOTION', 'BOTS_NO_BG_QUERY', 'EDITOR', 'VISUAL'] as const;

/** The font family Ghostty, WezTerm and kitty resolve. */
export const FONT_FAMILY = 'JetBrainsMono NF';

/** Terminal.app sets a tab's font by its PostScript name, which the Nerd Font's regular face carries. */
export const FONT_POSTSCRIPT_NAME = 'JetBrainsMonoNF-Regular';

/** What the pick reads. `inner` is the absolute program and arguments of the `bots ui` the window runs. */
export interface WindowRequest {
  platform: NodeJS.Platform;
  env: NodeJS.ProcessEnv;
  stdinTty: boolean;
  stdoutTty: boolean;
  /** The `--terminal` value, undefined when none was given. */
  terminal: string | undefined;
  home: string;
  exists(path: string): boolean;
  inner: string[];
}

/**
 * In place, a window with the argv that opens it, or a named terminal that is not installed.
 *
 * A `launcher` argv asks macOS for the window and exits with whether it could, so its exit code
 * says if a window opened. Any other argv is the terminal itself, which runs as long as its window.
 */
export type WindowPlan =
  | { kind: 'in-place'; reason: string }
  | { kind: 'window'; terminal: TerminalName; launcher: boolean; argv: string[] }
  | { kind: 'not-installed'; terminal: TerminalName; found: TerminalName[] };

// The app bundle each terminal installs as. Terminal.app ships with macOS, the
// others install into either Applications folder.
const APP_NAMES: Readonly<Record<TerminalName, string>> = {
  ghostty: 'Ghostty.app',
  wezterm: 'WezTerm.app',
  kitty: 'kitty.app',
  terminal: 'Terminal.app',
};

// `do script` runs a line in the user's shell, so every word is quoted with
// `quoted form of` and travels as an osascript argument, never pasted into
// this text. The font name is the first argument.
const TERMINAL_APP_SCRIPT = [
  'on run argv',
  '  set fontName to item 1 of argv',
  '  set commandLine to ""',
  '  repeat with i from 2 to count of argv',
  '    set commandLine to commandLine & quoted form of (item i of argv) & " "',
  '  end repeat',
  '  tell application "Terminal"',
  '    set newTab to do script commandLine',
  '    set font name of newTab to fontName',
  '    activate',
  '  end tell',
  'end run',
].join('\n');

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

function isSet(value: string | undefined): boolean {
  return typeof value === 'string' && value !== '';
}

/** Why the screen must run in the current terminal, else null when a window may open. */
function inPlaceReason(request: WindowRequest): string | null {
  const { env } = request;
  if (request.terminal === undefined) return 'the current terminal';
  if (request.terminal === 'here') return '--terminal here';
  if (isSet(env[WINDOW_MARKER])) return 'inside a window bots ui opened';
  if (request.platform !== 'darwin') return 'not macOS';
  if (isSet(env.SSH_CONNECTION) || isSet(env.SSH_TTY)) return 'over SSH';
  if (isSet(env.TMUX) || isSet(env.STY)) return 'inside tmux or screen';
  if (!request.stdinTty || !request.stdoutTty) return 'no TTY';
  return null;
}

/** The installed app bundle of one terminal, else null. */
function appPath(request: WindowRequest, terminal: TerminalName): string | null {
  const name = APP_NAMES[terminal];
  const folders =
    terminal === 'terminal'
      ? ['/System/Applications/Utilities', '/Applications/Utilities']
      : ['/Applications', join(request.home, 'Applications')];
  for (const folder of folders) {
    const path = join(folder, name);
    if (request.exists(path)) return path;
  }
  return null;
}

/**
 * The argv that opens one terminal's window running the inner command.
 *
 * Ghostty and Terminal.app start through Launch Services and take none of the
 * caller's env, so the marker and the carried variables go in through
 * `open --env` and `env`. WezTerm and kitty start as children, so the spawn
 * env carries them.
 */
function windowArgv(terminal: TerminalName, app: string, command: string[], env: NodeJS.ProcessEnv): string[] {
  const marker = `${WINDOW_MARKER}=1`;
  const carriedWords = CARRIED_ENV.filter((name) => isSet(env[name])).map((name) => `${name}=${env[name] as string}`);
  switch (terminal) {
    case 'ghostty':
      return [
        '/usr/bin/open',
        '-na',
        app,
        '--env',
        marker,
        ...carriedWords.flatMap((word) => ['--env', word]),
        '--args',
        `--font-family=${FONT_FAMILY}`,
        // Each window is its own Ghostty instance, which on macOS would stay running once the
        // screen exits and its window closes.
        '--quit-after-last-window-closed=true',
        '-e',
        ...command,
      ];
    case 'wezterm':
      return [
        join(app, 'Contents', 'MacOS', 'wezterm'),
        '--config',
        `font=wezterm.font("${FONT_FAMILY}")`,
        'start',
        '--always-new-process',
        '--',
        ...command,
      ];
    case 'kitty':
      return [join(app, 'Contents', 'MacOS', 'kitty'), '-o', `font_family=family="${FONT_FAMILY}"`, ...command];
    case 'terminal':
      return ['/usr/bin/osascript', '-e', TERMINAL_APP_SCRIPT, FONT_POSTSCRIPT_NAME, 'env', marker, ...carriedWords, ...command];
  }
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/**
 * Decide where `bots ui` draws the screen.
 *
 * With no `--terminal` value, or with `--terminal here`, the screen runs in the
 * current terminal. A named terminal runs in place too inside a window this
 * opened, off macOS, over SSH, inside tmux or screen, or without a TTY on stdin
 * and stdout, because there is no desktop window to open or nobody to look at
 * it. Otherwise the named terminal opens when it is installed, and a name that is
 * not one of the terminals runs in place with the reason `unknown terminal`.
 *
 * @param request - The platform, the env, the TTYs, the `--terminal` value, the home folder, a file probe and the inner command.
 * @returns The plan: in place with its reason, a window with its argv, or the named terminal missing with the ones found.
 */
export function planWindow(request: WindowRequest): WindowPlan {
  const reason = inPlaceReason(request);
  if (reason !== null) return { kind: 'in-place', reason };

  const command = [...request.inner, '--terminal', 'here', '--nerd-font'];
  const found = TERMINALS.filter((terminal) => appPath(request, terminal) !== null);
  const chosen = TERMINALS.find((terminal) => terminal === request.terminal);
  // The CLI refuses an unknown name before it gets here; a direct caller learns the name was
  // not one of the terminals, never that it asked for the current one.
  if (chosen === undefined) return { kind: 'in-place', reason: 'unknown terminal' };
  const app = appPath(request, chosen);
  if (app === null) return { kind: 'not-installed', terminal: chosen, found };
  return {
    kind: 'window',
    terminal: chosen,
    launcher: chosen === 'ghostty' || chosen === 'terminal',
    argv: windowArgv(chosen, app, command, request.env),
  };
}
