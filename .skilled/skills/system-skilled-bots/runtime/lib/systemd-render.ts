// ───────────────────────────────────────────────────────────────────
// MODULE: systemd Unit Renderer
// ───────────────────────────────────────────────────────────────────
//
// On Linux a schedule runs as systemd user units instead of a launchd job.
// The installer still renders one job document, the property list, and
// reads it back to prove what it installed, so this module turns that one
// document into units rather than keeping a second renderer that could drift
// from it. A calendar or interval job becomes a oneshot service and a timer.
// A calendar timer carries Persistent=true, so a fire missed while the machine
// was off runs once at the next boot; launchd catches up only a fire missed
// while the Mac slept, so this is a deliberate difference, not parity. systemd
// ignores Persistent= on an interval timer, so an interval timer has none and
// simply counts its interval again from boot. The drain job's watched folder becomes a path unit, and
// a kept-alive job becomes a service that systemd restarts. It also reads the
// property list the plist renderer writes, the subset with dict, array,
// string, integer and the two booleans, since Linux has no plutil.

import type { CalendarEntry } from './cron-translator.js';
import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The units one job renders to, and the unit `systemctl --user enable --now` starts. */
export interface SystemdUnits {
  service: string;
  timer: string | null;
  path: string | null;
  /** The timer, the path unit or, for a kept-alive job, the service itself. */
  trigger: string;
}

/** A unit name: the characters systemd allows, the shape every hub label already has. */
export const UNIT_NAME_PATTERN = /^[A-Za-z0-9][A-Za-z0-9:_.-]{0,200}$/;

/** The unit file suffixes one job may own, in the order they are removed. */
export const UNIT_SUFFIXES = ['.timer', '.path', '.service'] as const;

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

// ───────────────────────────────────────────────────────────────────
// 2. PROPERTY LIST READER
// ───────────────────────────────────────────────────────────────────

const ENTITIES: Record<string, string> = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&apos;': "'" };

function unescapeXml(text: string): string {
  return text.replace(/&(amp|lt|gt|quot|apos);/g, (entity) => ENTITIES[entity] ?? entity);
}

class PlistReader {
  private at = 0;

  constructor(private readonly text: string) {}

  private skip(): void {
    while (this.at < this.text.length && /\s/.test(this.text[this.at] as string)) this.at += 1;
  }

  private tag(): string {
    this.skip();
    if (this.text[this.at] !== '<') throw new Error(`expected a tag at ${this.at}`);
    const end = this.text.indexOf('>', this.at);
    if (end < 0) throw new Error('unclosed tag');
    const tag = this.text.slice(this.at + 1, end);
    this.at = end + 1;
    return tag;
  }

  private textUntil(close: string): string {
    const end = this.text.indexOf(`</${close}>`, this.at);
    if (end < 0) throw new Error(`no </${close}>`);
    const raw = this.text.slice(this.at, end);
    this.at = end + close.length + 3;
    return unescapeXml(raw);
  }

  private peekClose(name: string): boolean {
    this.skip();
    if (this.text.startsWith(`</${name}>`, this.at)) {
      this.at += name.length + 3;
      return true;
    }
    return false;
  }

  value(): unknown {
    const tag = this.tag();
    if (tag === 'string') return this.textUntil('string');
    if (tag === 'string/') return '';
    if (tag === 'integer') {
      const raw = this.textUntil('integer').trim();
      if (!/^-?\d+$/.test(raw)) throw new Error(`bad integer ${raw}`);
      return Number(raw);
    }
    if (tag === 'true/') return true;
    if (tag === 'false/') return false;
    if (tag === 'array/') return [];
    if (tag === 'dict/') return {};
    if (tag === 'array') {
      const items: unknown[] = [];
      while (!this.peekClose('array')) items.push(this.value());
      return items;
    }
    if (tag === 'dict') {
      const dict: Record<string, unknown> = {};
      while (!this.peekClose('dict')) {
        if (this.tag() !== 'key') throw new Error('expected a key');
        const key = this.textUntil('key');
        dict[key] = this.value();
      }
      return dict;
    }
    throw new Error(`unsupported tag <${tag}>`);
  }

  document(): unknown {
    const open = this.text.indexOf('<plist');
    if (open < 0) throw new Error('no plist element');
    this.at = this.text.indexOf('>', open) + 1;
    const top = this.value();
    if (!this.peekClose('plist')) throw new Error('no </plist>');
    return top;
  }
}

/**
 * Read a property list the plist renderer wrote into its JSON form, as
 * `plutil -convert json` would print it.
 *
 * @returns The top dictionary, or `plist-unreadable` naming what broke.
 */
export function parsePlistXml(text: string): Result<Record<string, unknown>> {
  try {
    const top = new PlistReader(text).document();
    if (top === null || typeof top !== 'object' || Array.isArray(top)) return { ok: false, reason: 'plist-unreadable', detail: 'the top value is not a dictionary' };
    return { ok: true, value: top as Record<string, unknown> };
  } catch (error: unknown) {
    return { ok: false, reason: 'plist-unreadable', detail: error instanceof Error ? error.message : String(error) };
  }
}

// ───────────────────────────────────────────────────────────────────
// 3. QUOTING
// ───────────────────────────────────────────────────────────────────

/** A specifier is `%x` in every unit setting, so a literal percent sign is doubled. */
function escapeSpecifiers(text: string): string {
  return text.replace(/%/g, '%%');
}

/** One ExecStart word: quoted, with backslash, quote, percent and dollar escaped so systemd neither splits nor expands it. */
function execWord(word: string): string {
  return `"${escapeSpecifiers(word).replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\$/g, '$$$$')}"`;
}

/** One Environment assignment, quoted whole. */
function environmentLine(name: string, value: string): string {
  return `Environment="${escapeSpecifiers(`${name}=${value}`).replace(/\\/g, '\\\\').replace(/"/g, '\\"')}"`;
}

function pad(value: number): string {
  return String(value).padStart(2, '0');
}

/**
 * The OnCalendar expressions of one launchd calendar entry. An absent key
 * matches every value, as in launchd, and weekday 0 and 7 are both Sunday.
 * launchd fires an entry holding both Day and Weekday when either matches,
 * as cron does, but one OnCalendar line holding both needs both, so such an
 * entry becomes two lines: one by weekday, one by date.
 */
export function systemdOnCalendar(entry: CalendarEntry): string[] {
  const month = entry.Month === undefined ? '*' : pad(entry.Month);
  const hour = entry.Hour === undefined ? '*' : pad(entry.Hour);
  const minute = entry.Minute === undefined ? '*' : pad(entry.Minute);
  const line = (weekday: number | undefined, day: number | undefined): string =>
    `${weekday === undefined ? '' : `${WEEKDAYS[weekday] ?? '*'} `}*-${month}-${day === undefined ? '*' : pad(day)} ${hour}:${minute}:00`;
  if (entry.Weekday !== undefined && entry.Day !== undefined) return [line(entry.Weekday, undefined), line(undefined, entry.Day)];
  return [line(entry.Weekday, entry.Day)];
}

/** A control character would end a unit line early and start a directive of its own. */
function hasControl(text: string): boolean {
  return /[\u0000-\u001f\u007f]/.test(text);
}

// ───────────────────────────────────────────────────────────────────
// 4. RENDER
// ───────────────────────────────────────────────────────────────────

function header(label: string): string {
  return `# Rendered by skilled bots from ${escapeSpecifiers(label)}.plist. Change it with bots schedule install, never by hand.`;
}

function stringList(value: unknown): string[] | null {
  return Array.isArray(value) && value.length > 0 && value.every((item) => typeof item === 'string') ? value : null;
}

/**
 * Render the systemd user units of one job document in its JSON form.
 *
 * @returns The units, or `systemd-job-invalid` naming the key it cannot express.
 */
export function renderSystemdUnits(job: Record<string, unknown>): Result<SystemdUnits> {
  const invalid = (detail: string): Result<SystemdUnits> => ({ ok: false, reason: 'systemd-job-invalid', detail });
  const label = job.Label;
  if (typeof label !== 'string' || !UNIT_NAME_PATTERN.test(label)) return invalid('Label');
  const argv = stringList(job.ProgramArguments);
  if (argv === null || argv.some(hasControl)) return invalid('ProgramArguments');
  for (const key of ['WorkingDirectory', 'StandardOutPath', 'StandardErrorPath']) {
    const value = job[key];
    if (typeof value === 'string' && hasControl(value)) return invalid(key);
  }
  const keptAlive = job.KeepAlive === true;
  const interval = job.StartInterval;
  const calendar = job.StartCalendarInterval;
  const queues = job.QueueDirectories;
  const throttle = typeof job.ThrottleInterval === 'number' ? job.ThrottleInterval : null;

  const service: string[] = [header(label), '[Unit]', `Description=skilled bots job ${escapeSpecifiers(label)}`, '', '[Service]'];
  service.push(keptAlive ? 'Type=simple' : 'Type=oneshot');
  if (typeof job.WorkingDirectory === 'string') service.push(`WorkingDirectory=${escapeSpecifiers(job.WorkingDirectory)}`);
  const environment = job.EnvironmentVariables;
  if (environment !== undefined) {
    if (environment === null || typeof environment !== 'object' || Array.isArray(environment)) return invalid('EnvironmentVariables');
    for (const [name, value] of Object.entries(environment as Record<string, unknown>)) {
      if (typeof value !== 'string' || hasControl(value) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) return invalid('EnvironmentVariables');
      service.push(environmentLine(name, value));
    }
  }
  service.push(`ExecStart=${argv.map(execWord).join(' ')}`);
  // launchd waits ThrottleInterval before it starts a queue job again. A path unit would restart the
  // drain at once while a request still waits in the folder, so the service holds the throttle itself.
  if (queues !== undefined && throttle !== null) service.push(`ExecStartPost=/bin/sleep ${throttle}`);
  if (keptAlive) {
    service.push('Restart=always');
    service.push(`RestartSec=${throttle ?? 10}`);
  }
  if (typeof job.StandardOutPath === 'string') service.push(`StandardOutput=append:${escapeSpecifiers(job.StandardOutPath)}`);
  if (typeof job.StandardErrorPath === 'string') service.push(`StandardError=append:${escapeSpecifiers(job.StandardErrorPath)}`);
  if (keptAlive) service.push('', '[Install]', 'WantedBy=default.target');

  let timer: string | null = null;
  let path: string | null = null;
  let trigger = `${label}.service`;
  if (typeof interval === 'number' || calendar !== undefined) {
    const lines = [header(label), '[Unit]', `Description=skilled bots schedule ${escapeSpecifiers(label)}`, '', '[Timer]'];
    if (typeof interval === 'number') {
      if (!Number.isSafeInteger(interval) || interval < 1) return invalid('StartInterval');
      lines.push(`OnActiveSec=${interval}s`, `OnUnitActiveSec=${interval}s`);
    } else {
      const entries = Array.isArray(calendar) ? calendar : [calendar];
      if (entries.length === 0) return invalid('StartCalendarInterval');
      const seen = new Set<string>();
      for (const entry of entries) {
        if (entry === null || typeof entry !== 'object') return invalid('StartCalendarInterval');
        for (const expression of systemdOnCalendar(entry as CalendarEntry)) {
          if (seen.has(expression)) continue;
          seen.add(expression);
          lines.push(`OnCalendar=${expression}`);
        }
      }
      lines.push('Persistent=true');
    }
    lines.push(`Unit=${label}.service`, '', '[Install]', 'WantedBy=timers.target');
    timer = `${lines.join('\n')}\n`;
    trigger = `${label}.timer`;
  } else if (queues !== undefined) {
    const folders = stringList(queues);
    if (folders === null || folders.some(hasControl)) return invalid('QueueDirectories');
    const lines = [header(label), '[Unit]', `Description=skilled bots queue ${escapeSpecifiers(label)}`, '', '[Path]'];
    for (const folder of folders) lines.push(`DirectoryNotEmpty=${escapeSpecifiers(folder)}`);
    lines.push(`Unit=${label}.service`, '', '[Install]', 'WantedBy=paths.target');
    path = `${lines.join('\n')}\n`;
    trigger = `${label}.path`;
  } else if (!keptAlive) {
    return invalid('StartCalendarInterval');
  }
  return { ok: true, value: { service: `${service.join('\n')}\n`, timer, path, trigger } };
}
