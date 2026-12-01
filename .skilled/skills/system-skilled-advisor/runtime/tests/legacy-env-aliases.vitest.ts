// ───────────────────────────────────────────────────────────────
// MODULE: Legacy Advisor Environment Alias Tests
// ───────────────────────────────────────────────────────────────

// The alias rule is what keeps a pre-rename export working, so the three cases
// that decide it are pinned here: the old name alone, both names set, and a key
// the rule must leave alone. Each case passes its own object, never process.env,
// so the module's import-time call cannot leak into what a case asserts.

import { describe, expect, it } from 'vitest';

import { applyLegacyAdvisorEnvAliases } from '../lib/legacy-env-aliases.js';

describe('applyLegacyAdvisorEnvAliases', () => {
  it('copies a legacy name to the current name when only the legacy one is set', () => {
    const env = applyLegacyAdvisorEnvAliases({ SYSTEM_SKILL_ADVISOR_DB_DIR: '/tmp/legacy-db' });

    expect(env.SYSTEM_SKILLED_ADVISOR_DB_DIR).toBe('/tmp/legacy-db');
  });

  it('keeps the current value when both names are set', () => {
    const env = applyLegacyAdvisorEnvAliases({
      SYSTEM_SKILL_ADVISOR_DB_DIR: '/tmp/legacy-db',
      SYSTEM_SKILLED_ADVISOR_DB_DIR: '/tmp/current-db',
    });

    expect(env.SYSTEM_SKILLED_ADVISOR_DB_DIR).toBe('/tmp/current-db');
  });

  it('leaves keys without the legacy prefix untouched', () => {
    const env = applyLegacyAdvisorEnvAliases({ SPECKIT_IPC_SOCKET_DIR: '/tmp/socket' });

    expect(env).toEqual({ SPECKIT_IPC_SOCKET_DIR: '/tmp/socket' });
  });
});
