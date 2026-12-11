// ───────────────────────────────────────────────────────────────────
// MODULE: Hub Repository Identity
// ───────────────────────────────────────────────────────────────────
//
// Every label, queue, lease and state folder is keyed by repository
// identity. The shared resolver returns null for a repository with no
// remote, and two such repositories would then collide on one key. This
// module adds the declared identity from bots/config.json on top of the
// shared resolver. An installed job keeps its pin for its own state lookup;
// the invoking shell is checked separately so a leftover pin cannot redirect
// a command into another repository's folders.

import { IDENTITY_PATTERN, readRepoConfig, repositoryIdentity } from './repo-config.js';

import type { RepoConfig, Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/** Names the source an identity was resolved from. */
export type IdentitySource = 'job' | 'config' | 'env' | 'origin';

/**
 * The identity an installed job carries in its own environment. It keeps
 * resolving that job's state if the checkout identity changes after install.
 */
export const PINNED_IDENTITY_ENV = 'SKILLED_BOTS_IDENTITY';

/** Holds an identity and the source it came from. */
export interface ResolvedIdentity {
  identity: string;
  source: IdentitySource;
}

/** Holds the checkout, its config and the environment an identity is resolved from. */
export interface IdentityInput {
  /** The repository checkout to resolve. */
  checkoutRoot: string;
  /** The config already read for that checkout. */
  config: RepoConfig;
  /** The environment the shared resolver and git see; defaults to process.env. */
  env?: NodeJS.ProcessEnv;
}

// ───────────────────────────────────────────────────────────────────
// 2. RESOLUTION
// ───────────────────────────────────────────────────────────────────

/**
 * Resolve the identity used to access state. An installed job's pin takes
 * precedence over the checkout config, and a pinned value that is not
 * `owner/name` is refused rather than skipped.
 *
 * @param input - Checkout root, its config and the environment.
 * @returns The identity and where it came from, or an identity refusal.
 */
export function resolveIdentity(input: IdentityInput): Result<ResolvedIdentity> {
  const env = input.env ?? process.env;
  const pinned = env[PINNED_IDENTITY_ENV]?.trim();
  if (pinned) {
    if (!IDENTITY_PATTERN.test(pinned)) return { ok: false, reason: 'identity-unknown', detail: `${PINNED_IDENTITY_ENV} is not owner/name` };
    return { ok: true, value: { identity: pinned, source: 'job' } };
  }
  if (input.config.identity !== null) {
    return { ok: true, value: { identity: input.config.identity, source: 'config' } };
  }
  const found = repositoryIdentity.currentRepository({
    root: input.checkoutRoot,
    env: input.env ?? process.env,
  });
  if (found.identity === null || found.source === null) {
    return { ok: false, reason: 'identity-unknown' };
  }
  return { ok: true, value: { identity: found.identity, source: found.source } };
}

/**
 * Check the invoking shell's identity pin against the repository before a CLI
 * operation or install can use it. Job contexts continue to resolve their own
 * installed pin through `resolveIdentity`.
 *
 * @param input - Checkout root, its config and the shell environment.
 * @returns A mismatch refusal, or success when the pin agrees or is unavailable.
 */
export function shellIdentityGuard(input: IdentityInput): Result<null> {
  const env = input.env ?? process.env;
  const pinned = env[PINNED_IDENTITY_ENV]?.trim();
  if (!pinned || !IDENTITY_PATTERN.test(pinned)) return { ok: true, value: null };

  const repository = input.config.identity ?? repositoryIdentity.currentRepository({ root: input.checkoutRoot, env }).identity;
  if (repository === null || identityKey(pinned) === identityKey(repository)) return { ok: true, value: null };

  return {
    ok: false,
    reason: 'identity-mismatch',
    detail: `${PINNED_IDENTITY_ENV} is ${pinned} but this repository is ${repository}; unset ${PINNED_IDENTITY_ENV}, or set "identity" in bots/config.json`,
  };
}

/**
 * Resolve identity before state access, preserving an installed job's pin.
 *
 * It reads bots/config.json itself so no caller can skip the declared
 * identity, and it refuses while identity is unknown. Shell pin mismatches
 * are checked separately at the CLI and install boundaries.
 *
 * @param checkoutRoot - The repository checkout the caller acts for.
 * @param env - The environment; defaults to process.env.
 * @returns The identity, or an identity or config refusal.
 */
export function identityGuard(checkoutRoot: string, env: NodeJS.ProcessEnv = process.env): Result<ResolvedIdentity> {
  const config = readRepoConfig(checkoutRoot);
  if (!config.ok) return config;
  return resolveIdentity({ checkoutRoot, config: config.value, env });
}

/**
 * Encode an identity as one folder name.
 *
 * Hosting services treat `owner/name` case-insensitively, so case variants
 * of one repository share a key. The rest is percent-encoded, which is
 * one-to-one and leaves no path separator in the name.
 *
 * @param identity - An `owner/name` identity.
 * @returns A filesystem-safe folder name.
 */
export function identityKey(identity: string): string {
  return encodeURIComponent(identity.toLowerCase());
}
