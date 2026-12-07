// ───────────────────────────────────────────────────────────────────
// MODULE: Cron Translator
// ───────────────────────────────────────────────────────────────────
//
// launchd takes calendar dictionaries that hold one integer per key, and a
// bot author writes cron. A translation that fires a superset or a subset
// of cron's fire set runs an unattended agent on the wrong days, so every
// cron string either becomes dictionaries that fire exactly as cron would
// or is refused with a named invariant id. This is the only cron reader in
// the hub: the checker, the installer, the slot lister and the schedule
// preview read its output.

import { nextSlots } from './slot-lister.js';

import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** One launchd StartCalendarInterval dictionary. A missing key is a wildcard. */
export interface CalendarEntry {
  Month?: number;
  Day?: number;
  Weekday?: number;
  Hour?: number;
  Minute?: number;
}

/** A launchd schedule, either calendar dictionaries or a fixed start interval. */
export type Translation =
  | { kind: 'calendar'; entries: CalendarEntry[] }
  | { kind: 'interval'; startInterval: number };

/** A cron string that parsed: five expanded fields, or a recognised special. */
export type ParsedCron =
  | { kind: 'fields'; fields: CronFields }
  | { kind: 'special'; name: '@reboot' | '@AppleNotOnBattery' };

/** One expanded field: the sorted values, and whether cron sees it as a star. */
export interface CronField {
  values: number[];
  /** Cron treats a field that starts with `*` as unrestricted for the day-field rule. */
  star: boolean;
  /** Every value of the field's range is present. */
  full: boolean;
}

/** The five expanded cron fields. */
export interface CronFields {
  minute: CronField;
  hour: CronField;
  day: CronField;
  month: CronField;
  weekday: CronField;
}

/** Above this many dictionaries the translator refuses instead of truncating. */
export const DICTIONARY_CAP = 128;

/** The interval launchd uses for an every-minute schedule. */
export const EVERY_MINUTE_INTERVAL = 60;

/**
 * What the translator does with a cron that restricts only one of the two
 * day fields. launchd documents a missing key as a wildcard but never states
 * how a lone Weekday or Day key behaves. A live fire log settled it: a job
 * with Hour, Minute and a lone Weekday fired on its weekday and stayed silent
 * the next day with the host awake, so the key is emitted alone. A lone Day
 * key takes the same rule because the same wildcard sentence covers both.
 * Setting this back to refuse restores the refusal by its own id.
 */
export type SingleDayFieldRule = 'emit' | 'refuse';
/** The rule in force for a cron that restricts only one day field. */
export const SINGLE_DAY_FIELD_RULE: SingleDayFieldRule = 'emit';

/** Every refusal id the translator can return, so the checker and tests share one list. */
export const CRON_REFUSALS = [
  'cron-empty',
  'cron-percent-stdin',
  'cron-reboot',
  'cron-apple-not-on-battery',
  'cron-macro-unknown',
  'cron-field-count',
  'cron-field-invalid',
  'cron-value-out-of-range',
  'cron-day-fields-and',
  'cron-single-day-field-unverified',
  'cron-over-cap',
] as const;

/** One refusal id from CRON_REFUSALS. */
export type CronRefusal = (typeof CRON_REFUSALS)[number];

const MACROS: Record<string, string> = {
  '@yearly': '0 0 1 1 *',
  '@annually': '0 0 1 1 *',
  '@monthly': '0 0 1 * *',
  '@weekly': '0 0 * * 0',
  '@daily': '0 0 * * *',
  '@midnight': '0 0 * * *',
  '@hourly': '0 * * * *',
};

const SPECIALS = ['@reboot', '@AppleNotOnBattery'] as const;

interface FieldSpec {
  name: keyof CronFields;
  min: number;
  max: number;
}

const FIELD_SPECS: readonly FieldSpec[] = [
  { name: 'minute', min: 0, max: 59 },
  { name: 'hour', min: 0, max: 23 },
  { name: 'day', min: 1, max: 31 },
  { name: 'month', min: 1, max: 12 },
  // Cron accepts 7 as a second Sunday; it folds to 0 after expansion.
  { name: 'weekday', min: 0, max: 7 },
];

const NUMBER = /^\d+$/;

function refuse(reason: CronRefusal, detail?: string): { ok: false; reason: CronRefusal; detail?: string } {
  return detail === undefined ? { ok: false, reason } : { ok: false, reason, detail };
}

// ───────────────────────────────────────────────────────────────────
// 2. PARSE
// ───────────────────────────────────────────────────────────────────

function parseNumber(text: string, spec: FieldSpec): Result<number> {
  if (!NUMBER.test(text)) return refuse('cron-field-invalid', `${spec.name}: ${text}`);
  const value = Number(text);
  if (value < spec.min || value > spec.max) {
    return refuse('cron-value-out-of-range', `${spec.name}: ${value} outside ${spec.min}-${spec.max}`);
  }
  return { ok: true, value };
}

function parseField(text: string, spec: FieldSpec): Result<CronField> {
  const values = new Set<number>();
  for (const part of text.split(',')) {
    const [rangeText, stepText, extra] = part.split('/');
    if (rangeText === undefined || rangeText === '' || extra !== undefined) {
      return refuse('cron-field-invalid', `${spec.name}: ${text}`);
    }
    let step = 1;
    if (stepText !== undefined) {
      if (!NUMBER.test(stepText) || Number(stepText) === 0) return refuse('cron-field-invalid', `${spec.name}: ${text}`);
      step = Number(stepText);
    }

    let low: number;
    let high: number;
    if (rangeText === '*') {
      low = spec.min;
      high = spec.max;
    } else {
      const bounds = rangeText.split('-');
      if (bounds.length > 2) return refuse('cron-field-invalid', `${spec.name}: ${text}`);
      const first = parseNumber(bounds[0] ?? '', spec);
      if (!first.ok) return first;
      low = first.value;
      if (bounds.length === 2) {
        const second = parseNumber(bounds[1] ?? '', spec);
        if (!second.ok) return second;
        high = second.value;
      } else {
        // `a/n` runs from a to the end of the range, as cron reads it.
        high = stepText === undefined ? low : spec.max;
      }
      if (high < low) return refuse('cron-field-invalid', `${spec.name}: ${text} runs backwards`);
    }
    for (let value = low; value <= high; value += step) values.add(value);
  }

  if (spec.name === 'weekday' && values.delete(7)) values.add(0);
  const sorted = [...values].sort((a, b) => a - b);
  const span = spec.name === 'weekday' ? 7 : spec.max - spec.min + 1;
  return { ok: true, value: { values: sorted, star: text.startsWith('*'), full: sorted.length === span } };
}

/**
 * Parse a cron string into expanded fields, or a recognised special such as
 * `@reboot`. Parsing succeeds for the specials so a checker can tell "valid
 * cron that launchd cannot express" from "not cron at all".
 *
 * @param expression - Five-field cron or a macro.
 * @returns The parsed form, or a refusal naming the defect.
 */
export function parseCron(expression: string): Result<ParsedCron> {
  const text = expression.trim();
  if (text === '') return refuse('cron-empty');
  if (text.includes('%')) return refuse('cron-percent-stdin', 'cron feeds text after % to stdin; launchd has no such channel');

  if (text.startsWith('@')) {
    const special = SPECIALS.find((name) => name === text);
    if (special !== undefined) return { ok: true, value: { kind: 'special', name: special } };
    const expanded = MACROS[text];
    if (expanded === undefined) return refuse('cron-macro-unknown', text);
    return parseCron(expanded);
  }

  const parts = text.split(/\s+/);
  if (parts.length !== FIELD_SPECS.length) {
    return refuse('cron-field-count', `expected ${FIELD_SPECS.length} fields, found ${parts.length}`);
  }
  const fields: Partial<CronFields> = {};
  for (const [index, spec] of FIELD_SPECS.entries()) {
    const field = parseField(parts[index] ?? '', spec);
    if (!field.ok) return field;
    fields[spec.name] = field.value;
  }
  return { ok: true, value: { kind: 'fields', fields: fields as CronFields } };
}

// ───────────────────────────────────────────────────────────────────
// 3. TRANSLATE
// ───────────────────────────────────────────────────────────────────

/** A field launchd should leave out: every value of its range is allowed. */
function omitted(field: CronField): boolean {
  return field.full;
}

/**
 * Decide how the two day fields reach launchd.
 *
 * Cron fires when either day field matches if both are restricted, and when
 * both match if either starts with `*`. launchd's documented rule for two
 * day keys is either-match, so the AND case has no exact translation.
 */
function dayKeys(fields: CronFields): Result<{ day: number[] | null; weekday: number[] | null }> {
  const dayRestricted = !fields.day.star || !fields.day.full;
  const weekdayRestricted = !fields.weekday.star || !fields.weekday.full;
  // A field written as `*` with every value is cron's unrestricted day field.
  const dayAll = fields.day.star && fields.day.full;
  const weekdayAll = fields.weekday.star && fields.weekday.full;

  if (dayAll && weekdayAll) return { ok: true, value: { day: null, weekday: null } };

  if (dayRestricted && weekdayRestricted) {
    if (fields.day.star || fields.weekday.star) {
      return refuse('cron-day-fields-and', 'cron needs both day fields to match here; launchd matches either');
    }
    return { ok: true, value: { day: fields.day.values, weekday: fields.weekday.values } };
  }

  // Exactly one day field restricts the schedule.
  const restrictedField = dayAll ? fields.weekday : fields.day;
  if (restrictedField.full) return { ok: true, value: { day: null, weekday: null } };
  if (SINGLE_DAY_FIELD_RULE === 'refuse') {
    return refuse(
      'cron-single-day-field-unverified',
      `a lone ${dayAll ? 'Weekday' : 'Day'} key is not yet confirmed to fire only on matching days`,
    );
  }
  return dayAll
    ? { ok: true, value: { day: null, weekday: fields.weekday.values } }
    : { ok: true, value: { day: fields.day.values, weekday: null } };
}

/**
 * Translate a cron string into launchd calendar dictionaries, or into
 * `StartInterval 60` for every minute, or refuse.
 *
 * The output order is fixed (month, day, weekday, hour, minute, each
 * ascending), so the same string always yields the same list.
 *
 * @param expression - Five-field cron or a macro.
 * @returns The translation, or a refusal with an invariant id from CRON_REFUSALS.
 */
export function translateCron(expression: string): Result<Translation> {
  const parsed = parseCron(expression);
  if (!parsed.ok) return parsed;
  if (parsed.value.kind === 'special') {
    return parsed.value.name === '@reboot'
      ? refuse('cron-reboot', 'launchd RunAtLoad also fires on every load, not only at boot')
      : refuse('cron-apple-not-on-battery', 'a power condition has no calendar form');
  }

  const fields = parsed.value.fields;
  if (omitted(fields.minute) && omitted(fields.hour) && omitted(fields.month)
    && fields.day.full && fields.weekday.full) {
    return { ok: true, value: { kind: 'interval', startInterval: EVERY_MINUTE_INTERVAL } };
  }

  const days = dayKeys(fields);
  if (!days.ok) return days;

  const axes: Array<[keyof CalendarEntry, number[] | null]> = [
    ['Month', omitted(fields.month) ? null : fields.month.values],
    ['Day', days.value.day],
    ['Weekday', days.value.weekday],
    ['Hour', omitted(fields.hour) ? null : fields.hour.values],
    ['Minute', omitted(fields.minute) ? null : fields.minute.values],
  ];

  const count = axes.reduce((product, [, values]) => product * (values === null ? 1 : values.length), 1);
  if (count > DICTIONARY_CAP) {
    return refuse('cron-over-cap', `${count} dictionaries exceed the cap of ${DICTIONARY_CAP}; split the schedule`);
  }

  let entries: CalendarEntry[] = [{}];
  for (const [key, values] of axes) {
    if (values === null) continue;
    entries = entries.flatMap((entry) => values.map((value) => ({ ...entry, [key]: value })));
  }
  return { ok: true, value: { kind: 'calendar', entries } };
}

// ───────────────────────────────────────────────────────────────────
// 4. PREVIEW
// ───────────────────────────────────────────────────────────────────

/** How many fire times a schedule preview lists. */
export const PREVIEW_SLOT_COUNT = 5;

/** What a schedule preview shows: the cron string, the zone its times are in and the next fire times. */
export interface SchedulePreview {
  expression: string;
  zone: string;
  slots: Date[];
}

/** The local time zone name, the zone every calendar slot is read in. */
export function localZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone || 'local';
}

/**
 * Preview a cron string's next fire times. A pure read, it writes nothing and
 * loads no job.
 *
 * @param expression - Five-field cron or a macro.
 * @param after - Exclusive start, the current time by default.
 * @param count - How many fire times to list.
 * @returns The trimmed expression, the local zone and the next slots, or the
 * first refusal met from the translator or the slot lister.
 */
export function previewCron(
  expression: string,
  after: Date = new Date(),
  count: number = PREVIEW_SLOT_COUNT,
): Result<SchedulePreview> {
  const translation = translateCron(expression);
  if (!translation.ok) return translation;
  const listed = nextSlots(translation.value, after, count);
  if (!listed.ok) return listed;
  return { ok: true, value: { expression: expression.trim(), zone: localZone(), slots: listed.value } };
}

const WEEKDAY_NAMES = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'] as const;

/**
 * Format a slot as local wall-clock text, `YYYY-MM-DD Ddd HH:MM`.
 *
 * @param at - The instant to read in the local zone.
 * @returns The zero-padded date, a three-letter English weekday and the zero-padded time.
 */
export function formatSlot(at: Date): string {
  const year = String(at.getFullYear()).padStart(4, '0');
  const month = String(at.getMonth() + 1).padStart(2, '0');
  const date = String(at.getDate()).padStart(2, '0');
  const hour = String(at.getHours()).padStart(2, '0');
  const minute = String(at.getMinutes()).padStart(2, '0');
  return `${year}-${month}-${date} ${WEEKDAY_NAMES[at.getDay()]} ${hour}:${minute}`;
}

// ───────────────────────────────────────────────────────────────────
// 5. SEVERAL STARTS
// ───────────────────────────────────────────────────────────────────

/**
 * Merge several cron starts of one bot into the single schedule its job runs.
 *
 * launchd runs one job per bot, so every cron start of the bot becomes
 * dictionaries of that one job, and the job fires on the union of the starts'
 * slots. An every-minute start already covers every minute of the others, so
 * it wins over any calendar list.
 *
 * @param expressions - The bot's cron starts, in the order the bot declares them.
 * @returns The merged translation, or the first refusal with the start it came from.
 */
export function translateCronStarts(expressions: readonly string[]): Result<Translation> {
  if (expressions.length === 0) return refuse('cron-empty', 'no cron start to translate');

  const translations: Translation[] = [];
  for (const [index, expression] of expressions.entries()) {
    const translated = translateCron(expression);
    if (!translated.ok) {
      return { ok: false, reason: translated.reason, detail: `starts[${index}]: ${translated.detail ?? expression.trim()}` };
    }
    translations.push(translated.value);
  }

  const [first] = translations;
  if (translations.length === 1 && first !== undefined) return { ok: true, value: first };

  if (translations.some((translation) => translation.kind === 'interval')) {
    return { ok: true, value: { kind: 'interval', startInterval: EVERY_MINUTE_INTERVAL } };
  }

  // A missing key is its own value, so {Hour: 9} and {Hour: 9, Minute: 0} stay apart.
  const seen = new Set<string>();
  const entries: CalendarEntry[] = [];
  for (const translation of translations) {
    if (translation.kind !== 'calendar') continue;
    for (const entry of translation.entries) {
      const key = JSON.stringify([entry.Month ?? null, entry.Day ?? null, entry.Weekday ?? null, entry.Hour ?? null, entry.Minute ?? null]);
      if (seen.has(key)) continue;
      seen.add(key);
      entries.push(entry);
    }
  }

  if (entries.length > DICTIONARY_CAP) {
    return refuse('cron-over-cap', `${entries.length} dictionaries across the starts exceed the cap of ${DICTIONARY_CAP}; split the schedule`);
  }
  return { ok: true, value: { kind: 'calendar', entries } };
}

/**
 * Preview the next slots of the merged schedule of every cron start, so a bot
 * with several starts previews the slots its one job fires at. A pure read, it
 * writes nothing and loads no job.
 *
 * The expression reads the starts joined by ` and `.
 *
 * @param expressions - The bot's cron starts, in the order the bot declares them.
 * @param after - Exclusive start, the current time by default.
 * @param count - How many fire times to list.
 * @returns The joined expression, the local zone and the next slots, or the
 * first refusal met from the translator or the slot lister.
 */
export function previewCronStarts(
  expressions: readonly string[],
  after: Date = new Date(),
  count: number = PREVIEW_SLOT_COUNT,
): Result<SchedulePreview> {
  const translation = translateCronStarts(expressions);
  if (!translation.ok) return translation;
  const listed = nextSlots(translation.value, after, count);
  if (!listed.ok) return listed;
  return {
    ok: true,
    value: {
      expression: expressions.map((expression) => expression.trim()).join(' and '),
      zone: localZone(),
      slots: listed.value,
    },
  };
}
