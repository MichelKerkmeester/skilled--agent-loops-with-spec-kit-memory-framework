// ───────────────────────────────────────────────────────────────────
// MODULE: Lifecycle Taxonomy Contract Tests
// ───────────────────────────────────────────────────────────────────

import { describe, expect, it } from 'vitest';

import { createRequire } from 'node:module';

const nodeRequire = createRequire(import.meta.url);

const TAXONOMY = '../../lib/deep-loop/lifecycle-taxonomy.cjs';

const taxonomy = nodeRequire(TAXONOMY) as {
  STOP_REASONS: Record<string, string>;
  GENERATION_STOP_REASONS: Record<string, string>;
  SESSION_OUTCOMES: Record<string, string>;
};

describe('lifecycle taxonomy (promoted contract)', () => {
  it('declares exactly the seven stopReasons in contractual order', () => {
    expect(Object.values(taxonomy.STOP_REASONS)).toEqual([
      'converged',
      'maxIterationsReached',
      'blockedStop',
      'manualStop',
      'error',
      'stuckRecovery',
      'userPaused',
      'maxDurationReached',
    ]);
  });

  it('declares exactly the four sessionOutcomes in contractual order', () => {
    expect(Object.values(taxonomy.SESSION_OUTCOMES)).toEqual([
      'keptBaseline',
      'promoted',
      'rolledBack',
      'advisoryOnly',
    ]);
  });

  it('declares the two generation stop reasons apart from the session enum', () => {
    expect(Object.values(taxonomy.GENERATION_STOP_REASONS)).toEqual(['rereviewCapReached', 'rereviewStalled']);
    expect(Object.isFrozen(taxonomy.GENERATION_STOP_REASONS)).toBe(true);
    expect(Object.values(taxonomy.STOP_REASONS)).not.toContain('rereviewCapReached');
  });

  it('freezes both enums', () => {
    expect(Object.isFrozen(taxonomy.STOP_REASONS)).toBe(true);
    expect(Object.isFrozen(taxonomy.SESSION_OUTCOMES)).toBe(true);
  });
});
