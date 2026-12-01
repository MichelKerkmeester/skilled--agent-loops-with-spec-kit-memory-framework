// ───────────────────────────────────────────────────────────────
// MODULE: Legacy Advisor Environment Aliases
// ───────────────────────────────────────────────────────────────

// Older shells, scripts and checkouts export the advisor's variables under the
// pre-rename prefix, and they keep doing so. The runtime reads only the current
// names, so the old ones are copied across when the module loads and stay
// supported indefinitely. A current name that is already set always wins.

export const LEGACY_ADVISOR_ENV_PREFIX = 'SYSTEM_SKILL_ADVISOR_';
export const ADVISOR_ENV_PREFIX = 'SYSTEM_SKILLED_ADVISOR_';

export function applyLegacyAdvisorEnvAliases(env: NodeJS.ProcessEnv = process.env): NodeJS.ProcessEnv {
  // Snapshot the keys first: the loop adds keys, and a live key list would make
  // the walk depend on insertion order.
  for (const key of Object.keys(env)) {
    if (!key.startsWith(LEGACY_ADVISOR_ENV_PREFIX)) {
      continue;
    }
    const aliasKey = `${ADVISOR_ENV_PREFIX}${key.slice(LEGACY_ADVISOR_ENV_PREFIX.length)}`;
    if (env[aliasKey] === undefined) {
      env[aliasKey] = env[key];
    }
  }
  return env;
}

applyLegacyAdvisorEnvAliases(process.env);
