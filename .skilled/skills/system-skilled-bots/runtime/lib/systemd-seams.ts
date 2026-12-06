// ───────────────────────────────────────────────────────────────────
// MODULE: systemd User Seams
// ───────────────────────────────────────────────────────────────────
//
// The installer reaches the scheduler through one seam, a launchctl and a
// plutil call, and every transaction, hold and read-back is written against
// it. On Linux this module answers those same calls with systemd user units,
// so the transaction stays one piece of code on both systems.
//
// The job document still lands as a property list, in a jobs folder under the
// account's config home, because the read-back and the install check read it.
// bootstrap renders that document into units under `systemd/user`, reloads the
// user manager and enables the trigger, and a label counts as loaded while its
// units exist. A launchd disable is a hold the scheduler keeps across logins,
// so a held label is kept in a file beside the job documents and bootstrap
// writes no unit for it, as launchd loads nothing for a disabled label. Every
// systemctl call is `systemctl --user`, so nothing needs root. Paths come from
// the account's home, never the shell's XDG variables, for the same reason the
// launchd job pins its environment: a fired job must land where the verbs look.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';

import { writeStateAtomic, writeTextAtomic } from '../../../system-deep-loop/runtime/lib/deep-loop/atomic-state.js';
import { parsePlistXml, renderSystemdUnits, UNIT_SUFFIXES } from './systemd-render.js';

import type { CommandResult, InstallerSeams } from './installer.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The domain the systemd seams report, where launchd reports `gui/<uid>`. */
export const SYSTEMD_DOMAIN = 'systemd-user';

/** The exit status launchd gives `print` for a label it does not hold, kept so status reads both backends the same way. */
const NOT_FOUND = 113;

/** The exit status launchd gives `bootstrap` for a disabled label. */
const HELD = 5;

/** What the seams need: the account home, its config home and the systemctl runner, which a test replaces. */
export interface SystemdSeamInput {
  accountHome: string;
  /** `<account home>/.config`. */
  configHome: string;
  /** Runs `systemctl --user <args>`. */
  systemctl(args: string[]): CommandResult;
}

const COMMAND_TIMEOUT_MS = 30_000;

// ───────────────────────────────────────────────────────────────────
// 2. HELPERS
// ───────────────────────────────────────────────────────────────────

/** The real user manager: `systemctl --user`. */
export function runSystemctl(args: string[]): CommandResult {
  const run = spawnSync('systemctl', ['--user', ...args], { encoding: 'utf8', timeout: COMMAND_TIMEOUT_MS });
  return {
    status: run.error !== undefined ? null : run.status,
    stdout: typeof run.stdout === 'string' ? run.stdout : '',
    stderr: run.error !== undefined ? run.error.message : typeof run.stderr === 'string' ? run.stderr : '',
  };
}

function ok(stdout = ''): CommandResult {
  return { status: 0, stdout, stderr: '' };
}

function fail(status: number, stderr: string): CommandResult {
  return { status, stdout: '', stderr };
}

/** The label a `<domain>/<label>` target names. */
function labelOf(target: string): string {
  const slash = target.indexOf('/');
  return slash < 0 ? target : target.slice(slash + 1);
}

// ───────────────────────────────────────────────────────────────────
// 3. SEAMS
// ───────────────────────────────────────────────────────────────────

/**
 * The installer seams for a Linux host, every scheduler call answered through
 * systemd user units. The checker is the caller's, since it is not the scheduler's.
 */
export function systemdSeams(input: SystemdSeamInput): Omit<InstallerSeams, 'checker'> {
  const agentsDir = join(input.configHome, 'skilled-bots', 'jobs');
  const unitDir = join(input.configHome, 'systemd', 'user');
  const holdsFile = join(agentsDir, 'held-labels.json');

  const holds = (): Set<string> => {
    try {
      const parsed = JSON.parse(readFileSync(holdsFile, 'utf8')) as unknown;
      return new Set(Array.isArray(parsed) ? parsed.filter((item): item is string => typeof item === 'string') : []);
    } catch {
      return new Set();
    }
  };
  const writeHolds = (labels: Set<string>): void => {
    mkdirSync(agentsDir, { recursive: true });
    writeStateAtomic(holdsFile, [...labels].sort());
  };
  const unitFiles = (label: string): string[] => UNIT_SUFFIXES.map((suffix) => join(unitDir, `${label}${suffix}`)).filter((file) => existsSync(file));
  const triggerOf = (label: string): string | null => {
    for (const suffix of UNIT_SUFFIXES) {
      if (existsSync(join(unitDir, `${label}${suffix}`))) return `${label}${suffix}`;
    }
    return null;
  };
  const isEnabled = (label: string): boolean => {
    const trigger = triggerOf(label);
    return trigger !== null && input.systemctl(['is-enabled', '--quiet', trigger]).status === 0;
  };
  const stop = (label: string): CommandResult => {
    const trigger = triggerOf(label);
    if (trigger === null || !isEnabled(label)) return ok();
    return input.systemctl(['disable', '--now', trigger]);
  };

  const launchctl = (args: string[]): CommandResult => {
    const [verb = '', target = '', path = ''] = args;
    switch (verb) {
      case 'print-disabled': {
        const lines = [...holds()].map((label) => `\t"${label}" => disabled`);
        return ok(`disabled services = {\n${lines.join('\n')}\n}\n`);
      }
      case 'disable': {
        const label = labelOf(target);
        const held = holds();
        held.add(label);
        writeHolds(held);
        return stop(label);
      }
      case 'enable': {
        const held = holds();
        held.delete(labelOf(target));
        writeHolds(held);
        return ok();
      }
      case 'bootstrap': {
        let parsed;
        try {
          parsed = parsePlistXml(readFileSync(path, 'utf8'));
        } catch (error: unknown) {
          return fail(2, `bootstrap: ${String(error)}`);
        }
        if (!parsed.ok) return fail(2, `bootstrap: ${parsed.reason}: ${parsed.detail ?? ''}`);
        const units = renderSystemdUnits(parsed.value);
        if (!units.ok) return fail(2, `bootstrap: ${units.reason}: ${units.detail ?? ''}`);
        const label = parsed.value.Label as string;
        // launchd loads nothing for a disabled label, so a held label leaves no unit for systemd to start.
        if (holds().has(label)) return fail(HELD, `held disabled: ${label}`);
        mkdirSync(unitDir, { recursive: true });
        writeTextAtomic(join(unitDir, `${label}.service`), units.value.service);
        if (units.value.timer !== null) writeTextAtomic(join(unitDir, `${label}.timer`), units.value.timer);
        if (units.value.path !== null) writeTextAtomic(join(unitDir, `${label}.path`), units.value.path);
        const reload = input.systemctl(['daemon-reload']);
        if (reload.status !== 0) return reload;
        return input.systemctl(['enable', '--now', units.value.trigger]);
      }
      case 'bootout': {
        const label = labelOf(target);
        if (triggerOf(label) === null) return fail(3, `no units for ${label}`);
        const stopped = stop(label);
        if (stopped.status !== 0) return stopped;
        for (const file of unitFiles(label)) rmSync(file, { force: true });
        return input.systemctl(['daemon-reload']);
      }
      case 'print': {
        // A label is loaded while its units exist, as a launchd job is while bootstrapped; bootout removes them.
        const label = labelOf(target);
        if (triggerOf(label) === null) return fail(NOT_FOUND, `Could not find service "${label}"`);
        const shown = input.systemctl(['show', `${label}.service`, '-p', 'ActiveState', '-p', 'ExecMainStartTimestampMonotonic', '-p', 'ExecMainStatus']);
        if (shown.status !== 0) return shown;
        const values = new Map(shown.stdout.split('\n').map((line) => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)] as const));
        const state = values.get('ActiveState') === 'active' ? 'running' : 'waiting';
        const exit = values.get('ExecMainStartTimestampMonotonic') === '0' ? '(never exited)' : values.get('ExecMainStatus') ?? '';
        return ok(`${label} = {\n\tstate = ${state}\n\tlast exit code = ${exit}\n}\n`);
      }
      default:
        return fail(64, `launchctl ${verb} has no systemd form`);
    }
  };

  const plutil = (args: string[]): CommandResult => {
    const file = args.at(-1) ?? '';
    let parsed;
    try {
      parsed = parsePlistXml(readFileSync(file, 'utf8'));
    } catch (error: unknown) {
      return fail(1, String(error));
    }
    if (!parsed.ok) return fail(1, `${file}: ${parsed.detail ?? parsed.reason}`);
    if (args[0] === '-lint') return ok(`${file}: OK\n`);
    if (args[0] === '-convert' && args[1] === 'json') return ok(JSON.stringify(parsed.value));
    return fail(64, `plutil ${args[0] ?? ''} has no systemd form`);
  };

  return { agentsDir, accountHome: input.accountHome, domain: SYSTEMD_DOMAIN, launchctl, plutil };
}
