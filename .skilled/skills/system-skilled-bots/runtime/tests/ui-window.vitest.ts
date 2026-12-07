// ───────────────────────────────────────────────────────────────────
// MODULE: UI Window Tests
// ───────────────────────────────────────────────────────────────────
//
// The window pick is pure, so every case hands it a fake filesystem and env and
// reads the plan back. No test here opens a window.

import { describe, expect, it } from 'vitest';

import { FONT_FAMILY, FONT_POSTSCRIPT_NAME, WINDOW_MARKER, planWindow } from '../lib/ui-window.js';

import type { WindowRequest } from '../lib/ui-window.js';

const HOME = '/Users/someone';
const GHOSTTY = '/Applications/Ghostty.app';
const WEZTERM = '/Applications/WezTerm.app';
const KITTY = '/Applications/kitty.app';
const TERMINAL = '/System/Applications/Utilities/Terminal.app';
const INNER = ['/usr/local/bin/node', '/repo/.skilled/bin/bots.cjs', 'ui', '--repo', '/repo', '--skilled-tree', '/repo'];
const TAIL = ['--terminal', 'here', '--nerd-font'];

/** A desktop session on macOS with the named app folders installed. */
function request(installed: string[], extra: Partial<WindowRequest> = {}): WindowRequest {
  const present = new Set(installed);
  return {
    platform: 'darwin',
    env: { PATH: '/usr/local/bin:/usr/bin:/bin', HOME },
    stdinTty: true,
    stdoutTty: true,
    terminal: undefined,
    home: HOME,
    exists: (path) => present.has(path),
    inner: INNER,
    ...extra,
  };
}

describe('planWindow picks the first installed terminal', () => {
  it('opens Ghostty in the font with the marker and the caller PATH', () => {
    const plan = planWindow(request([GHOSTTY, WEZTERM, KITTY, TERMINAL]));
    expect(plan).toEqual({
      kind: 'window',
      terminal: 'ghostty',
      launcher: true,
      argv: [
        '/usr/bin/open',
        '-na',
        GHOSTTY,
        '--env',
        `${WINDOW_MARKER}=1`,
        '--env',
        'PATH=/usr/local/bin:/usr/bin:/bin',
        '--args',
        `--font-family=${FONT_FAMILY}`,
        '--quit-after-last-window-closed=true',
        '-e',
        ...INNER,
        ...TAIL,
      ],
    });
  });

  it('finds an app in the home Applications folder', () => {
    const plan = planWindow(request([`${HOME}/Applications/Ghostty.app`]));
    expect(plan.kind === 'window' && plan.argv[2]).toBe(`${HOME}/Applications/Ghostty.app`);
  });

  it('falls to WezTerm with the font override and a new process', () => {
    const plan = planWindow(request([WEZTERM, KITTY, TERMINAL]));
    expect(plan).toEqual({
      kind: 'window',
      terminal: 'wezterm',
      launcher: false,
      argv: [
        `${WEZTERM}/Contents/MacOS/wezterm`,
        '--config',
        `font=wezterm.font("${FONT_FAMILY}")`,
        'start',
        '--always-new-process',
        '--',
        ...INNER,
        ...TAIL,
      ],
    });
  });

  it('falls to kitty with the font_family override', () => {
    const plan = planWindow(request([KITTY, TERMINAL]));
    expect(plan).toEqual({
      kind: 'window',
      terminal: 'kitty',
      launcher: false,
      argv: [`${KITTY}/Contents/MacOS/kitty`, '-o', `font_family=family="${FONT_FAMILY}"`, ...INNER, ...TAIL],
    });
  });

  it('falls to Terminal.app, passing the font and every word as osascript arguments', () => {
    const plan = planWindow(request([TERMINAL]));
    expect(plan.kind).toBe('window');
    if (plan.kind !== 'window') return;
    expect(plan.terminal).toBe('terminal');
    expect(plan.launcher).toBe(true);
    const [osascript, flag, script, ...rest] = plan.argv;
    expect(osascript).toBe('/usr/bin/osascript');
    expect(flag).toBe('-e');
    expect(script).toContain('quoted form of (item i of argv)');
    expect(script).toContain('do script commandLine');
    expect(script).toContain('set font name of newTab to fontName');
    expect(rest).toEqual([FONT_POSTSCRIPT_NAME, 'env', `${WINDOW_MARKER}=1`, 'PATH=/usr/local/bin:/usr/bin:/bin', ...INNER, ...TAIL]);
  });

  it('carries the state root and the look settings into a Launch Services window, never the terminal it left', () => {
    const env = {
      PATH: '/bin',
      HOME,
      SKILLED_BOTS_STATE_ROOT: '/tmp/state',
      XDG_STATE_HOME: '/tmp/xdg',
      NO_COLOR: '1',
      BOTS_NO_MOTION: '1',
      EDITOR: 'vim',
      TERM_PROGRAM: 'Apple_Terminal',
      SECRET_TOKEN: 'never',
    };
    const carried = ['PATH=/bin', 'SKILLED_BOTS_STATE_ROOT=/tmp/state', 'XDG_STATE_HOME=/tmp/xdg', 'NO_COLOR=1', 'BOTS_NO_MOTION=1', 'EDITOR=vim'];
    const ghostty = planWindow(request([GHOSTTY], { env }));
    expect(ghostty.kind === 'window' && ghostty.argv.slice(3, 3 + 2 * (carried.length + 1))).toEqual(
      [`${WINDOW_MARKER}=1`, ...carried].flatMap((word) => ['--env', word]),
    );
    const terminal = planWindow(request([TERMINAL], { env }));
    expect(terminal.kind === 'window' && terminal.argv.slice(4, 6 + carried.length)).toEqual(['env', `${WINDOW_MARKER}=1`, ...carried]);
    for (const plan of [ghostty, terminal]) {
      expect(plan.kind === 'window' && plan.argv.some((word) => word.includes('TERM_PROGRAM') || word.includes('SECRET_TOKEN'))).toBe(false);
    }
  });

  it('leaves PATH out when the caller has none', () => {
    const plan = planWindow(request([GHOSTTY], { env: { HOME } }));
    expect(plan.kind === 'window' && plan.argv.some((word) => word.startsWith('PATH='))).toBe(false);
  });

  it('runs in place when no terminal is installed', () => {
    expect(planWindow(request([]))).toEqual({ kind: 'in-place', reason: 'no terminal found' });
  });
});

describe('planWindow with --terminal', () => {
  it('opens the named terminal over an earlier one', () => {
    const plan = planWindow(request([GHOSTTY, TERMINAL], { terminal: 'terminal' }));
    expect(plan.kind === 'window' && plan.terminal).toBe('terminal');
  });

  it('names the terminals found when the named one is not installed', () => {
    expect(planWindow(request([GHOSTTY, TERMINAL], { terminal: 'kitty' }))).toEqual({
      kind: 'not-installed',
      terminal: 'kitty',
      found: ['ghostty', 'terminal'],
    });
  });
});

describe('planWindow runs in place', () => {
  const cases: Array<[string, Partial<WindowRequest>]> = [
    ['off macOS', { platform: 'linux' }],
    ['over SSH by SSH_CONNECTION', { env: { SSH_CONNECTION: '10.0.0.1 22 10.0.0.2 50000' } }],
    ['over SSH by SSH_TTY', { env: { SSH_TTY: '/dev/ttys001' } }],
    ['inside tmux', { env: { TMUX: '/tmp/tmux-501/default,1,0' } }],
    ['inside screen', { env: { STY: '1234.pts-0.host' } }],
    ['without a TTY on stdin', { stdinTty: false }],
    ['without a TTY on stdout', { stdoutTty: false }],
    ['with --terminal here', { terminal: 'here' }],
    ['inside a window it opened', { env: { [WINDOW_MARKER]: '1' } }],
  ];

  for (const [name, extra] of cases) {
    it(name, () => {
      expect(planWindow(request([GHOSTTY, TERMINAL], extra)).kind).toBe('in-place');
    });
  }

  it('runs in place inside tmux even when a terminal is named', () => {
    expect(planWindow(request([], { terminal: 'kitty', env: { TMUX: '/tmp/tmux-501/default,1,0' } })).kind).toBe('in-place');
  });

  it('ignores an empty SSH or tmux variable', () => {
    expect(planWindow(request([GHOSTTY], { env: { SSH_CONNECTION: '', TMUX: '' } })).kind).toBe('window');
  });
});
