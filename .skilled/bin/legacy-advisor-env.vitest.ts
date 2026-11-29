// Older shells and checkouts still export the pre-rename advisor environment
// names. The alias keeps those exports working, and the current name wins when an
// operator exports both.

import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const requireCjs = createRequire(import.meta.url);
const HERE = dirname(fileURLToPath(import.meta.url));
const { applyLegacyAdvisorEnvAliases } = requireCjs(join(HERE, 'lib', 'legacy-advisor-env.cjs'));

describe('legacy advisor environment aliases', () => {
  it('copies a legacy-only key to the current name', () => {
    const env = applyLegacyAdvisorEnvAliases({ SYSTEM_SKILL_ADVISOR_MAX_TOKENS: '120' });

    expect(env.SYSTEM_SKILLED_ADVISOR_MAX_TOKENS).toBe('120');
  });

  it('keeps the current name when both are set', () => {
    const env = applyLegacyAdvisorEnvAliases({
      SYSTEM_SKILL_ADVISOR_MAX_TOKENS: '120',
      SYSTEM_SKILLED_ADVISOR_MAX_TOKENS: '80',
    });

    expect(env.SYSTEM_SKILLED_ADVISOR_MAX_TOKENS).toBe('80');
  });

  it('leaves unrelated keys untouched', () => {
    const env = applyLegacyAdvisorEnvAliases({
      PATH: '/usr/bin',
      SYSTEM_SKILLED_ADVISOR_MAX_TOKENS: '80',
    });

    expect(env).toEqual({ PATH: '/usr/bin', SYSTEM_SKILLED_ADVISOR_MAX_TOKENS: '80' });
  });
});
