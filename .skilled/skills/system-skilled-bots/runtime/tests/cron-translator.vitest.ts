// ───────────────────────────────────────────────────────────────────
// MODULE: Cron Translator Tests
// ───────────────────────────────────────────────────────────────────
//
// The matrix rows are cron field by form (star, list, range, step, macro).
// A translation must be exact or refused, so each refusal is asserted by id.

import { describe, expect, it } from 'vitest';

import {
  CRON_REFUSALS,
  DICTIONARY_CAP,
  PREVIEW_SLOT_COUNT,
  SINGLE_DAY_FIELD_RULE,
  formatSlot,
  parseCron,
  previewCron,
  previewCronStarts,
  translateCron,
  translateCronStarts,
} from '../lib/cron-translator.js';
import { nextSlots } from '../lib/slot-lister.js';

import type { CalendarEntry } from '../lib/cron-translator.js';

function entries(expression: string): CalendarEntry[] {
  const result = translateCron(expression);
  if (!result.ok) throw new Error(`${expression} refused: ${result.reason}`);
  if (result.value.kind !== 'calendar') throw new Error(`${expression} is not a calendar translation`);
  return result.value.entries;
}

function refusal(expression: string): string {
  const result = translateCron(expression);
  if (result.ok) throw new Error(`${expression} translated`);
  return result.reason;
}

describe('translateCron: expansion', () => {
  it('yields 48 dictionaries for every 15 minutes in every second hour', () => {
    const list = entries('*/15 0-23/2 * * *');
    expect(list).toHaveLength(48);
    expect(list[0]).toEqual({ Hour: 0, Minute: 0 });
    expect(list[47]).toEqual({ Hour: 22, Minute: 45 });
  });

  it('keeps both day fields in one dictionary per time when both are restricted', () => {
    expect(entries('0 9 1 * 1')).toEqual([{ Day: 1, Weekday: 1, Hour: 9, Minute: 0 }]);
  });

  it('expands lists, ranges, a-from steps and months, and omits wildcard keys', () => {
    expect(entries('0,30 9-10 * * *')).toEqual([
      { Hour: 9, Minute: 0 }, { Hour: 9, Minute: 30 }, { Hour: 10, Minute: 0 }, { Hour: 10, Minute: 30 },
    ]);
    expect(entries('50/5 * * 6 *')).toEqual([{ Month: 6, Minute: 50 }, { Month: 6, Minute: 55 }]);
  });

  it('expands the daily and hourly macros', () => {
    expect(entries('@daily')).toEqual([{ Hour: 0, Minute: 0 }]);
    expect(entries('@hourly')).toEqual([{ Minute: 0 }]);
  });

  it('maps weekday 7 to 0 so 0,7 yields one Sunday entry', () => {
    expect(entries('0 9 1 * 0,7')).toEqual([{ Day: 1, Weekday: 0, Hour: 9, Minute: 0 }]);
  });

  it('emits every minute as StartInterval 60, including a full step', () => {
    expect(translateCron('* * * * *')).toEqual({ ok: true, value: { kind: 'interval', startInterval: 60 } });
    expect(translateCron('*/1 * * * *')).toEqual({ ok: true, value: { kind: 'interval', startInterval: 60 } });
  });

  it('is deterministic', () => {
    expect(translateCron('*/20 1,3 1-2 * 5')).toEqual(translateCron('*/20 1,3 1-2 * 5'));
  });

  it('translates a cron at the cap within the time bound', () => {
    const started = performance.now();
    // 16 minutes in each of 8 hours lands exactly on the cap.
    expect(entries('0-15 0-7 * * *')).toHaveLength(DICTIONARY_CAP);
    expect(performance.now() - started).toBeLessThan(50);
  });
});

describe('translateCron: day-field rules', () => {
  it('emits a lone day field alone for the weekday worked example', () => {
    // A fire log showed a lone Weekday key fires only on its weekday.
    expect(SINGLE_DAY_FIELD_RULE).toBe('emit');
    expect(entries('0 9 * * 1-5')).toEqual([1, 2, 3, 4, 5].map((Weekday) => ({ Weekday, Hour: 9, Minute: 0 })));
    expect(entries('0 0 1 * *')).toEqual([{ Day: 1, Hour: 0, Minute: 0 }]);
    expect(entries('@weekly')).toEqual([{ Weekday: 0, Hour: 0, Minute: 0 }]);
  });

  it('refuses a day pair cron reads as AND, which launchd cannot express', () => {
    expect(refusal('0 9 */2 * 1')).toBe('cron-day-fields-and');
  });

  it('treats a full day field next to a star as no day restriction', () => {
    expect(entries('0 9 1-31 * *')).toEqual([{ Hour: 9, Minute: 0 }]);
    expect(entries('0 9 * * 0-6')).toEqual([{ Hour: 9, Minute: 0 }]);
  });
});

describe('translateCron: refusals', () => {
  it('gives @reboot, @AppleNotOnBattery, percent-stdin and past-cap four distinct ids', () => {
    const ids = [
      refusal('@reboot'),
      refusal('@AppleNotOnBattery'),
      refusal('0 9 * * * echo %hello'),
      refusal('*/5 8-18 * * *'),
    ];
    expect(ids).toEqual(['cron-reboot', 'cron-apple-not-on-battery', 'cron-percent-stdin', 'cron-over-cap']);
    expect(new Set(ids).size).toBe(4);
  });

  it('parses @reboot before the translate step refuses it', () => {
    expect(parseCron('@reboot')).toEqual({ ok: true, value: { kind: 'special', name: '@reboot' } });
  });

  it('names the would-be count in the cap refusal instead of truncating', () => {
    const result = translateCron('*/5 8-18 * * *');
    expect(result).toMatchObject({ ok: false, reason: 'cron-over-cap' });
    expect(result.ok ? '' : result.detail).toContain('132');
  });

  it('refuses malformed input with named ids', () => {
    expect(refusal('')).toBe('cron-empty');
    expect(refusal('   ')).toBe('cron-empty');
    expect(refusal('@fortnightly')).toBe('cron-macro-unknown');
    expect(refusal('0 9 * *')).toBe('cron-field-count');
    expect(refusal('0 9 * * mon')).toBe('cron-field-invalid');
    expect(refusal('0 9-5 * * *')).toBe('cron-field-invalid');
    expect(refusal('*/0 * * * *')).toBe('cron-field-invalid');
    expect(refusal('60 * * * *')).toBe('cron-value-out-of-range');
    expect(refusal('0 0 0 * *')).toBe('cron-value-out-of-range');
  });

  it('only ever returns an id from the published list', () => {
    for (const expression of ['@reboot', '', '0 9 * * 1-5', '0 9 */2 * 1', '61 * * * *', 'x']) {
      const result = translateCron(expression);
      if (!result.ok) expect(CRON_REFUSALS).toContain(result.reason);
    }
  });
});

describe('IO-18 schedule preview', () => {
  it('previews five weekday fire times in the local zone', () => {
    const start = new Date(2026, 10, 30, 12, 0);
    const preview = previewCron('0 9 * * 1-5', start);
    if (!preview.ok) throw new Error(`0 9 * * 1-5 refused: ${preview.reason}`);
    const slots = preview.value.slots;

    expect(PREVIEW_SLOT_COUNT).toBe(5);
    expect(slots).toHaveLength(5);
    for (const slot of slots) {
      expect(slot.getHours()).toBe(9);
      expect(slot.getMinutes()).toBe(0);
      expect(slot.getDay()).toBeGreaterThanOrEqual(1);
      expect(slot.getDay()).toBeLessThanOrEqual(5);
    }
    for (let index = 1; index < slots.length; index += 1) {
      expect(slots[index].getTime()).toBeGreaterThan(slots[index - 1].getTime());
    }
    expect(slots[0].getTime()).toBeGreaterThan(start.getTime());
    expect(preview.value.zone).toBe(Intl.DateTimeFormat().resolvedOptions().timeZone);
    expect(preview.value.expression).toBe('0 9 * * 1-5');
    expect(slots.map(formatSlot)).toEqual([
      '2026-12-01 Tue 09:00',
      '2026-12-02 Wed 09:00',
      '2026-12-03 Thu 09:00',
      '2026-12-04 Fri 09:00',
      '2026-12-07 Mon 09:00',
    ]);
  });

  it('refuses a reboot schedule with the translator id', () => {
    expect(previewCron('@reboot')).toMatchObject({ ok: false, reason: 'cron-reboot' });
  });

  it('previews an every-minute schedule one interval apart', () => {
    const start = new Date(2026, 10, 30, 12, 0);
    const preview = previewCron('* * * * *', start, 3);
    if (!preview.ok) throw new Error(`* * * * * refused: ${preview.reason}`);
    expect(preview.value.slots.map((slot) => slot.getTime())).toEqual([
      start.getTime() + 60_000,
      start.getTime() + 120_000,
      start.getTime() + 180_000,
    ]);
  });

  it('refuses a zero count and finds no slot for an impossible date', () => {
    const weekday = translateCron('0 9 * * 1-5');
    if (!weekday.ok) throw new Error(`0 9 * * 1-5 refused: ${weekday.reason}`);
    expect(nextSlots(weekday.value, new Date(2026, 10, 30, 12, 0), 0)).toEqual({ ok: false, reason: 'slot-count-invalid' });

    const feb30 = translateCron('0 0 30 2 *');
    if (!feb30.ok) throw new Error(`0 0 30 2 * refused: ${feb30.reason}`);
    expect(nextSlots(feb30.value, new Date(2026, 10, 30, 12, 0), 5)).toEqual({ ok: true, value: [] });
  });

  it('crosses a 31-day window without skipping a slot', () => {
    const preview = previewCron('0 0 1 * *', new Date(2026, 10, 30, 12, 0));
    if (!preview.ok) throw new Error(`0 0 1 * * refused: ${preview.reason}`);

    expect(preview.value.slots.map(formatSlot)).toEqual([
      '2026-12-01 Tue 00:00',
      '2027-01-01 Fri 00:00',
      '2027-02-01 Mon 00:00',
      '2027-03-01 Mon 00:00',
      '2027-04-01 Thu 00:00',
    ]);
  });

  it('never lists a slot at the start instant', () => {
    const preview = previewCron('0 9 * * 1-5', new Date(2026, 11, 1, 9, 0), 1);
    if (!preview.ok) throw new Error(`0 9 * * 1-5 refused: ${preview.reason}`);

    expect(preview.value.slots.map(formatSlot)).toEqual(['2026-12-02 Wed 09:00']);
  });
});

describe('IO-37 several cron starts merge into one schedule', () => {
  it('returns one start unchanged', () => {
    expect(translateCronStarts(['0 9 * * *'])).toEqual(translateCron('0 9 * * *'));
  });

  it('concatenates the entries of two starts in start order', () => {
    expect(translateCronStarts(['0 9 * * *', '30 17 * * 1-5'])).toEqual({
      ok: true,
      value: { kind: 'calendar', entries: [...entries('0 9 * * *'), ...entries('30 17 * * 1-5')] },
    });
  });

  it('keeps equal entries once across the starts', () => {
    const merged = translateCronStarts(['0 9 * * *', '0 9 * * *']);
    if (!merged.ok) throw new Error(`two equal starts refused: ${merged.reason}`);
    if (merged.value.kind !== 'calendar') throw new Error('two equal starts are not a calendar translation');
    expect(merged.value.entries).toHaveLength(1);
  });

  it('lets an every-minute start cover the others', () => {
    expect(translateCronStarts(['* * * * *', '0 9 * * *'])).toEqual({
      ok: true,
      value: { kind: 'interval', startInterval: 60 },
    });
  });

  it('refuses a merged list past the cap while each start fits', () => {
    expect(entries('0,5,10,15,20,25,30,35,40,45,50,55 0-9 * * *')).toHaveLength(120);
    expect(entries('1 0-9 * * *')).toHaveLength(10);
    expect(translateCronStarts(['0,5,10,15,20,25,30,35,40,45,50,55 0-9 * * *', '1 0-9 * * *']))
      .toMatchObject({ ok: false, reason: 'cron-over-cap' });
  });

  it('names the start that refused', () => {
    const refused = translateCronStarts(['0 9 * * *', '@reboot']);
    expect(refused).toMatchObject({ ok: false, reason: 'cron-reboot' });
    const detail = refused.ok ? '' : refused.detail ?? '';
    expect(detail.startsWith('starts[1]: ')).toBe(true);
  });

  it('refuses an empty list', () => {
    expect(translateCronStarts([])).toMatchObject({ ok: false, reason: 'cron-empty' });
  });

  it('previews the merged slots of two starts in time order', () => {
    const after = new Date(2026, 11, 1, 8, 0);
    const preview = previewCronStarts(['0 9 * * *', '30 7 * * *'], after, 4);
    if (!preview.ok) throw new Error(`two starts refused: ${preview.reason}`);
    expect(preview.value.expression).toBe('0 9 * * * and 30 7 * * *');
    expect(preview.value.slots.map(formatSlot)).toEqual([
      '2026-12-01 Tue 09:00',
      '2026-12-02 Wed 07:30',
      '2026-12-02 Wed 09:00',
      '2026-12-03 Thu 07:30',
    ]);

    expect(previewCronStarts(['0 9 * * *'], after, 1)).toEqual(previewCron('0 9 * * *', after, 1));
    expect(previewCronStarts(['0 9 * * *', '@reboot'])).toMatchObject({ ok: false, reason: 'cron-reboot' });
  });
});
