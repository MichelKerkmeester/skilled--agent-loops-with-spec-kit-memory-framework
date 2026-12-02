// ───────────────────────────────────────────────────────────────────
// MODULE: Routine Block Tests
// ───────────────────────────────────────────────────────────────────
//
// The block rules, the floor and the delivery mapping are proven here.

import { describe, expect, it } from 'vitest';

import { translateCron, translateCronStarts } from '../lib/cron-translator.js';
import { parseDefinition, parseTrigger } from '../lib/definition.js';
import { buildRequest, eventMatchesStart, readEventPath } from '../lib/request-record.js';
import { checkRoutineFloor, checkStartsFloor, cronExpressions, describeStart, parseRoutine, renderTrigger, routineDelivery } from '../lib/routine.js';
import { schedulePeriodSeconds } from '../lib/slot-accounting.js';

import type { Trigger } from '../lib/definition.js';

const ROUTINE_LINES = [
  'routine:',
  '  what: the morning digest',
  '  starts:',
  '    - {kind: cron, expression: "15 */6 * * *"}',
  '  does: tell',
];

function bot(lines: string[]): string {
  return ['---', 'id: digest', ...lines, 'runtime: {kind: cli-codex}', 'isolation: shared', '---', 'Summarize the commits.'].join('\n');
}

function block(extra: Record<string, unknown>): Record<string, unknown> {
  return {
    what: 'the morning digest',
    starts: [{ kind: 'cron', expression: '15 */6 * * *' }],
    does: 'tell',
    until: 'the digest is sent',
    ...extra,
  };
}

describe('routine block', () => {
  it('renders the trigger from the first start', () => {
    const parsed = parseRoutine(block({}), parseTrigger);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(renderTrigger(parsed.value)).toEqual({ kind: 'cron', expression: '15 */6 * * *' });

    const definition = parseDefinition(bot(ROUTINE_LINES));
    if (!definition.ok) throw new Error(definition.reason);
    expect(definition.value.trigger).toEqual({ kind: 'cron', expression: '15 */6 * * *' });

    expect(describeStart(definition.value.trigger)).toBe('every 6h');
    expect(describeStart({ kind: 'cron', expression: '0 2 * * *' })).toBe('daily 02:00');
  });

  it('refuses a start under fifteen minutes', () => {
    const translation = translateCron('*/5 * * * *');
    if (!translation.ok) throw new Error(translation.reason);
    const period = schedulePeriodSeconds(translation.value, new Date('2026-11-25T12:00:00Z'));
    expect(checkRoutineFloor('*/5 * * * *', period)).toMatchObject({ ok: false, reason: 'routine-floor-15-minutes' });
    expect(checkRoutineFloor('*/15 * * * *', 900)).toEqual({ ok: true, value: null });
    expect(checkRoutineFloor('0 2 * * *', 86400)).toEqual({ ok: true, value: null });
    expect(checkRoutineFloor('0 2 1 1 *', null)).toEqual({ ok: true, value: null });
  });

  it('maps does tell to local-only delivery', () => {
    expect(routineDelivery({ does: 'tell' }, { mode: 'targets', targets: [], onFailure: null }, false))
      .toEqual({ ok: true, value: { mode: 'local-only' } });
    expect(routineDelivery({ does: 'act' }, { mode: 'targets', targets: ['desktop'], onFailure: null }, true))
      .toEqual({ ok: true, value: { mode: 'targets', targets: ['desktop'], onFailure: null } });

    const definition = parseDefinition(bot(ROUTINE_LINES));
    if (!definition.ok) throw new Error(definition.reason);
    expect(definition.value.delivery).toEqual({ mode: 'local-only' });
  });

  it('refuses a check with no outcome', () => {
    expect(parseRoutine(block({ until: undefined, until_check: 'test -f reports/digest.md' }), parseTrigger))
      .toMatchObject({ ok: false, reason: 'routine-until-check-without-outcome' });

    const parsed = parseRoutine(block({}), parseTrigger);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(parsed.value.until).toBe('the digest is sent');
    expect(parsed.value.untilCheck).toBeNull();
  });

  it('refuses each parse name by name', () => {
    const cases: Array<[string, unknown]> = [
      ['routine-trigger-conflict', parseDefinition(bot(['trigger: {kind: manual}', 'routine:', '  what: x', '  starts:', '    - {kind: manual}', '  does: act']))],
      ['routine-tell-with-targets', parseDefinition(bot(['routine:', '  what: x', '  starts:', '    - {kind: manual}', '  does: tell', 'delivery: local-only']))],
      ['routine-starts-empty', parseRoutine(block({ starts: [] }), parseTrigger)],
      ['routine-starts-multiple-cron', parseRoutine(block({ starts: [{ kind: 'cron', expression: '0 9 * * *' }, { kind: 'cron', expression: '0 18 * * *' }, { kind: 'manual' }] }), parseTrigger)],
      ['routine-starts-cron-not-first', parseRoutine(block({ starts: [{ kind: 'manual' }, { kind: 'cron', expression: '0 9 * * *' }] }), parseTrigger)],
      ['routine-starts-multiple', parseRoutine(block({ starts: [{ kind: 'cron', expression: '0 9 * * *' }, { kind: 'queue', name: 'inbox' }] }), parseTrigger)],
      ['routine-until-shell-metacharacters', parseRoutine(block({ until: 'the digest is sent; then stop' }), parseTrigger)],
    ];
    for (const [name, result] of cases) {
      expect(result, name).toMatchObject({ ok: false, reason: name });
    }
  });
});

describe('WF-07 event start', () => {
  const START = { kind: 'event', source: 'clickup', events: ['taskStatusUpdated'], field: { path: 'history_items.0.after.status', equals: 'code review' } };
  const PAYLOAD = {
    event: 'taskStatusUpdated',
    task_id: 'task-1',
    webhook_id: 'hook-1',
    history_items: [{ id: 'hist-9', field: 'status', before: { status: 'in progress' }, after: { status: 'code review' } }],
  };

  it('parses an event start as the routine one start and phrases it', () => {
    const parsed = parseRoutine(block({ starts: [START] }), parseTrigger);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(renderTrigger(parsed.value)).toEqual(START);
    expect(describeStart(renderTrigger(parsed.value))).toBe('on clickup taskStatusUpdated');
  });

  it('refuses an unknown source by name, not as a field defect', () => {
    const parsed = parseRoutine(block({ starts: [{ ...START, source: 'jira' }] }), parseTrigger);
    expect(parsed).toMatchObject({ ok: false, reason: 'routine-event-source-unknown' });
    if (parsed.ok) throw new Error('expected a refusal');
    expect(parsed.detail?.startsWith('starts[0]: ')).toBe(true);
  });

  it('keeps an event start the one start', () => {
    expect(parseRoutine(block({ starts: [START, { kind: 'manual' }] }), parseTrigger)).toMatchObject({ ok: false, reason: 'routine-starts-multiple' });
  });

  it('takes a ClickUp status move onto the after status and maps it onto the enqueue path', () => {
    expect(readEventPath(PAYLOAD, 'history_items.0.after.status')).toBe('code review');
    expect(readEventPath(PAYLOAD, 'history_items.1.after.status')).toBeUndefined();
    expect(readEventPath(PAYLOAD, 'constructor')).toBeUndefined();
    expect(eventMatchesStart(START, 'taskStatusUpdated', PAYLOAD)).toBe(true);
    expect(eventMatchesStart(START, 'taskCreated', PAYLOAD)).toBe(false);
    const moved = { ...PAYLOAD, history_items: [{ ...PAYLOAD.history_items[0], after: { status: 'to do' } }] };
    expect(eventMatchesStart(START, 'taskStatusUpdated', moved)).toBe(false);
    expect(eventMatchesStart({ events: ['taskStatusUpdated'], field: null }, 'taskStatusUpdated', moved)).toBe(true);

    const request = buildRequest({
      workflowId: 'review-on-status',
      source: START.source,
      eventId: `${PAYLOAD.webhook_id}:${PAYLOAD.history_items[0]?.id ?? ''}`,
      target: { identity: 'acme/tool', path: '/tmp/checkout' },
    });
    if (!request.ok) throw new Error(request.reason);
    expect(request.value).toMatchObject({ source: 'clickup', idempotencyKey: 'clickup:hook-1:hist-9' });
  });
});

describe('IO-37 several cron starts on one routine', () => {
  const CRON = { kind: 'cron', expression: '*/30 * * * *' };
  const EVENT: Trigger = { kind: 'event', source: 'clickup', events: ['taskStatusUpdated'], field: { path: 'history_items.0.after.status', equals: 'code review' } };
  const AROUND = new Date(2026, 5, 10, 12, 0);

  it('measures the floor over the merged slots of two cron starts', () => {
    for (const expression of ['0 9 * * *', '5 9 * * *']) {
      const translated = translateCron(expression);
      if (!translated.ok) throw new Error(translated.reason);
      expect(checkRoutineFloor(expression, schedulePeriodSeconds(translated.value, AROUND))).toEqual({ ok: true, value: null });
    }

    const merged = translateCronStarts(['0 9 * * *', '5 9 * * *']);
    if (!merged.ok) throw new Error(merged.reason);
    const period = schedulePeriodSeconds(merged.value, AROUND);
    expect(period).toBe(300);

    const refused = checkStartsFloor(['0 9 * * *', '5 9 * * *'], period);
    expect(refused).toMatchObject({ ok: false, reason: 'routine-floor-15-minutes' });
    const detail = refused.ok ? '' : refused.detail ?? '';
    expect(detail).toContain('"0 9 * * *"');
    expect(detail).toContain('"5 9 * * *"');
  });

  it('accepts two cron starts whose merged slots stay apart', () => {
    const merged = translateCronStarts(['0 9 * * *', '0 18 * * *']);
    if (!merged.ok) throw new Error(merged.reason);
    const period = schedulePeriodSeconds(merged.value, AROUND);
    expect(period).toBe(32400);
    expect(checkStartsFloor(['0 9 * * *', '0 18 * * *'], period)).toEqual({ ok: true, value: null });
  });

  it('accepts two cron starts exactly 15 minutes apart', () => {
    const merged = translateCronStarts(['0 9 * * *', '15 9 * * *']);
    if (!merged.ok) throw new Error(merged.reason);
    const period = schedulePeriodSeconds(merged.value, AROUND);
    expect(period).toBe(900);
    expect(checkStartsFloor(['0 9 * * *', '15 9 * * *'], period)).toEqual({ ok: true, value: null });
  });

  it('takes one cron start beside one event start in either order', () => {
    for (const starts of [[CRON, EVENT], [EVENT, CRON]]) {
      const parsed = parseRoutine(block({ starts }), parseTrigger);
      if (!parsed.ok) throw new Error(parsed.reason);
      expect(renderTrigger(parsed.value)).toEqual(EVENT);
      expect(parsed.value.starts).toHaveLength(2);
    }

    const definition = parseDefinition(bot([
      'routine:',
      '  what: the review',
      '  starts:',
      '    - {kind: cron, expression: "*/30 * * * *"}',
      '    - {kind: event, source: clickup, events: [taskStatusUpdated], field: {path: history_items.0.after.status, equals: "code review"}}',
      '  does: tell',
    ]));
    if (!definition.ok) throw new Error(definition.reason);
    expect(definition.value.trigger).toEqual(EVENT);
  });

  it('still refuses any other second start', () => {
    expect(parseRoutine(block({ starts: [CRON, EVENT, EVENT] }), parseTrigger)).toMatchObject({ ok: false, reason: 'routine-starts-multiple' });
    expect(parseRoutine(block({ starts: [EVENT, EVENT] }), parseTrigger)).toMatchObject({ ok: false, reason: 'routine-starts-multiple' });
    expect(parseRoutine(block({ starts: [CRON, { kind: 'manual' }] }), parseTrigger)).toMatchObject({ ok: false, reason: 'routine-starts-multiple' });
  });

  it('accepts cron starts only and keeps the first as the trigger', () => {
    const starts = [{ kind: 'cron', expression: '0 9 * * *' }, { kind: 'cron', expression: '0 18 * * *' }];
    const parsed = parseRoutine(block({ starts }), parseTrigger);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(renderTrigger(parsed.value)).toEqual(starts[0]);
    expect(cronExpressions(parsed.value, renderTrigger(parsed.value))).toEqual(['0 9 * * *', '0 18 * * *']);

    const three = parseRoutine(block({ starts: [...starts, { kind: 'cron', expression: '0 12 * * *' }] }), parseTrigger);
    expect(three.ok).toBe(true);

    const definition = parseDefinition(bot([
      'routine:',
      '  what: the digest',
      '  starts:',
      '    - {kind: cron, expression: "0 9 * * *"}',
      '    - {kind: cron, expression: "0 18 * * *"}',
      '  does: tell',
    ]));
    if (!definition.ok) throw new Error(definition.reason);
    expect(definition.value.trigger).toEqual({ kind: 'cron', expression: '0 9 * * *' });
  });

  it('lists the cron expressions a definition schedules', () => {
    expect(cronExpressions(null, { kind: 'cron', expression: '0 9 * * *' })).toEqual(['0 9 * * *']);
    expect(cronExpressions(null, { kind: 'manual' })).toEqual([]);

    const parsed = parseRoutine(block({ starts: [CRON, EVENT] }), parseTrigger);
    if (!parsed.ok) throw new Error(parsed.reason);
    expect(cronExpressions(parsed.value, EVENT)).toEqual(['*/30 * * * *']);
  });

  it('refuses two cron starts beside another start by the cron name', () => {
    expect(parseRoutine(block({ starts: [CRON, { kind: 'cron', expression: '0 18 * * *' }, EVENT] }), parseTrigger))
      .toMatchObject({ ok: false, reason: 'routine-starts-multiple-cron' });
  });
});
