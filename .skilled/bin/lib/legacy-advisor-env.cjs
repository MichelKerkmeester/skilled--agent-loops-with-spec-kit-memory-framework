// Older shells and checkouts still export the pre-rename advisor environment names.
'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const LEGACY_ADVISOR_ENV_PREFIX = 'SYSTEM_SKILL_ADVISOR_';
const ADVISOR_ENV_PREFIX = 'SYSTEM_SKILLED_ADVISOR_';

// ─────────────────────────────────────────────────────────────────────────────
// 2. ALIASING
// ─────────────────────────────────────────────────────────────────────────────

// The new name wins: a legacy key only fills a slot the new name left unset, so an
// operator who exports both keeps the value they set on the current name.
function applyLegacyAdvisorEnvAliases(env = process.env) {
  for (const key of Object.keys(env)) {
    if (!key.startsWith(LEGACY_ADVISOR_ENV_PREFIX)) continue;
    const aliasKey = ADVISOR_ENV_PREFIX + key.slice(LEGACY_ADVISOR_ENV_PREFIX.length);
    if (env[aliasKey] === undefined) {
      env[aliasKey] = env[key];
    }
  }
  return env;
}

module.exports = {
  LEGACY_ADVISOR_ENV_PREFIX,
  ADVISOR_ENV_PREFIX,
  applyLegacyAdvisorEnvAliases,
};
