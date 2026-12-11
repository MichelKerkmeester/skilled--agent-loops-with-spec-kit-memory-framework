// ───────────────────────────────────────────────────────────────────
// MODULE: Bot Run Context
// ───────────────────────────────────────────────────────────────────
//
// The exit codes, the refusal causes and the bot context, named apart from
// the runner so a verb that only reads a state root loads them without
// loading the runner, its dispatch, its isolation or its delivery. Such a
// verb returns one of these exits and prints one of these causes when it
// refuses, and it reads the checkout, identity and state root the context
// resolves. Nothing it does needs the runner.
//
// The refusal causes are the runner's own taxonomy, so a refusal a read verb
// prints carries the same reason and class a run would record. The context
// resolves the repository config, the identity and the state root under the
// environment it is given, which is the job's environment for every verb.

import { createRequire } from 'node:module';

import { resolveIdentity, shellIdentityGuard } from './identity.js';
import { readRepoConfig } from './repo-config.js';
import { userStateRoot } from './state-root.js';

import type { RepoConfig, Result } from './repo-config.js';
import type { FailureClass } from './run-record.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

const requireCjs = createRequire(import.meta.url);

const lifecycleTaxonomy = requireCjs('../../../system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs') as {
  STOP_REASONS: Record<string, string>;
};

const STOP = lifecycleTaxonomy.STOP_REASONS;

/** CLI exit codes. A refusal, a run failure, a parked run and a message that waits each have their own. */
export const EXIT_CODES = Object.freeze({
  completed: 0,
  runFailure: 1,
  usage: 2,
  recursionGuard: 3,
  refused: 4,
  awaitingDecision: 5,
  /** A chat message that was saved and queued, and runs when the bot is free. */
  waiting: 6,
});

/** The causes a run can be refused for before dispatch, with the exit each records. */
export const REFUSAL_CAUSES = Object.freeze({
  'definition-missing': { reason: 'definition-missing', class: null },
  'definition-malformed': { reason: 'definition-malformed', class: 'author' },
  'definition-unapproved': { reason: 'definition-unapproved', class: 'operator' },
  'definition-drifted': { reason: 'definition-drifted', class: 'operator' },
  'identity-unknown': { reason: 'identity-unknown', class: 'operator' },
  'identity-mismatch': { reason: 'identity-mismatch', class: 'operator' },
  'run-folder-refused': { reason: 'run-folder-refused', class: 'environment' },
  disabled: { reason: 'disabled', class: null },
  'routine-fatigued': { reason: 'routine-fatigued', class: null },
  'routine-completed': { reason: 'routine-completed', class: null },
  'awaiting-decision-hold': { reason: STOP.blockedStop as string, class: null },
  'awaiting-resume-hold': { reason: STOP.blockedStop as string, class: null },
  'needs-you-unreadable': { reason: STOP.blockedStop as string, class: 'operator' },
  'needs-you-unlistable': { reason: STOP.blockedStop as string, class: 'environment' },
  'resume-item-invalid': { reason: 'resume-item-invalid', class: 'operator' },
  'lease-held': { reason: 'lease-held', class: null },
  paused: { reason: STOP.userPaused as string, class: null },
  'precheck-failed': { reason: 'precheck-failed', class: null },
  'precheck-silent': { reason: 'precheck-silent', class: null },
  'posture-refused': { reason: 'posture-refused', class: 'author' },
  'apps-unenforceable': { reason: 'apps-unenforceable', class: 'author' },
  'apps-refused': { reason: 'apps-refused', class: 'author' },
  'body-secret': { reason: 'body-secret', class: 'author' },
  'secret-unknown': { reason: 'secret-unknown', class: 'operator' },
  'secret-store-unreadable': { reason: 'secret-store-unreadable', class: 'environment' },
  'cursor-unreadable': { reason: 'cursor-unreadable', class: 'operator' },
  'skill-unknown': { reason: 'skill-unknown', class: 'author' },
  'skill-unreadable': { reason: 'skill-unreadable', class: 'environment' },
  'skill-too-large': { reason: 'skill-too-large', class: 'author' },
  'skills-over-budget': { reason: 'skills-over-budget', class: 'author' },
  'skill-changed': { reason: 'skill-changed', class: 'operator' },
  'prompt-over-budget': { reason: 'prompt-over-budget', class: 'author' },
  'agents-md-too-large': { reason: 'agents-md-too-large', class: 'author' },
  'agents-md-unreadable': { reason: 'agents-md-unreadable', class: 'author' },
  'read-only-unconfined': { reason: 'read-only-unconfined', class: 'environment' },
  'result-ledger-unbound': { reason: 'result-ledger-unbound', class: 'environment' },
  'worktree-refused': { reason: 'worktree-refused', class: 'operator' },
  'worktree-setup-failed': { reason: 'worktree-setup-failed', class: 'environment' },
  'parked-worktree-missing': { reason: 'parked-worktree-missing', class: 'operator' },
  'resume-posture-changed': { reason: 'resume-posture-changed', class: 'author' },
  'schedule-stale': { reason: 'schedule-stale', class: 'operator' },
  'continuation-superseded': { reason: 'continuation-superseded', class: null },
} as const satisfies Record<string, { reason: string; class: FailureClass | null }>);

/** The name of one cause a run can be refused for. */
export type RefusalCause = keyof typeof REFUSAL_CAUSES;

/** Everything a verb needs to find one repository's bots and state. */
export interface BotContext {
  checkoutRoot: string;
  skilledTree: string;
  config: RepoConfig;
  identity: string;
  stateRoot: string;
}

// ───────────────────────────────────────────────────────────────────
// 2. CONTEXT & PATHS
// ───────────────────────────────────────────────────────────────────

/** Check the invoking shell's pin without changing the environment a job resolves. */
export function checkShellIdentity(checkoutRoot: string, env: NodeJS.ProcessEnv = process.env): Result<null> {
  const config = readRepoConfig(checkoutRoot);
  if (!config.ok) return { ok: false, reason: config.reason, ...(config.detail === undefined ? {} : { detail: config.detail }) };
  return shellIdentityGuard({ checkoutRoot, config: config.value, env });
}

/**
 * Read the repository config and identity and resolve the state root.
 *
 * @returns The context, or a config refusal or `identity-unknown`.
 */
export function resolveBotContext(input: { checkoutRoot: string; skilledTree: string; env?: NodeJS.ProcessEnv }): Result<BotContext> {
  const env = input.env ?? process.env;
  const config = readRepoConfig(input.checkoutRoot);
  if (!config.ok) return config;
  const identity = resolveIdentity({ checkoutRoot: input.checkoutRoot, config: config.value, env });
  if (!identity.ok) return identity;
  return {
    ok: true,
    value: {
      checkoutRoot: input.checkoutRoot,
      skilledTree: input.skilledTree,
      config: config.value,
      identity: identity.value.identity,
      stateRoot: userStateRoot(config.value, env),
    },
  };
}

// The path is named beside the parser, so a read verb can find a definition without loading the
// runner. It is re-exported here because the verbs that read it take their context from this module.
export { definitionPath } from './definition.js';
