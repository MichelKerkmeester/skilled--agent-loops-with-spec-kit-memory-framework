// ───────────────────────────────────────────────────────────────────
// MODULE: Approval Ladder
// ───────────────────────────────────────────────────────────────────
//
// A bot asks before an action for one of four reasons, tried in order, and the
// first answer wins: a kind of action, then a rule, then auto-review, then
// extra vigilance. Only the first rung and the bot fallback are implemented,
// because no store supplies a rule, an auto-review switch or an extra-vigilant
// switch. Rungs 2 to 4 are not implemented, and this module never returns
// them. A standing grant attaches to one bot and one kind, never to a phrase,
// and the caller passes the live one it read, so this module still does no
// I/O. An answer itself still records once or deny. The module is pure,
// so it does no I/O and prints nothing.

import type { ActionKind } from './action-kind.js';

// ───────────────────────────────────────────────────────────────────
// 1. RUNGS
// ───────────────────────────────────────────────────────────────────

/** The four rungs in OpenBot's order. */
export const RUNGS = ['kind', 'rule', 'auto-review', 'extra-vigilant'] as const;

/** Where the ladder ends when no rung decides, not a fifth rung. */
export const RUNG_FALLBACK = 'bot' as const;

/** Every rung a grant may name, the fallback included. */
export const GRANT_RUNGS = [...RUNGS, RUNG_FALLBACK] as const;

/** A rung a grant may name. */
export type GrantRung = (typeof GRANT_RUNGS)[number];

/** The rungs no store supplies, so they are not implemented. */
export const NOT_IMPLEMENTED_RUNGS = ['rule', 'auto-review', 'extra-vigilant'] as const;

// ───────────────────────────────────────────────────────────────────
// 2. SCOPES
// ───────────────────────────────────────────────────────────────────

/** The two scopes an answer may grant. */
export const SCOPES = ['once', 'deny'] as const;

/** A scope an answer may grant. */
export type GrantScope = (typeof SCOPES)[number];

/**
 * Named so a reader sees what is refused. The command line raises grant-scope-unsupported for a conversation-wide
 * allow, because no store holds one, so this module raises nothing. Always is no answer scope either: the answer
 * records once and writes a standing grant beside it.
 */
export const UNSUPPORTED_SCOPES = ['conversation'] as const;

/** The answers a NO reads as. */
export const NO_ANSWERS = ['deny', 'no', 'n', 'reject'] as const;

// ───────────────────────────────────────────────────────────────────
// 3. DECISION
// ───────────────────────────────────────────────────────────────────

/**
 * What the ladder decided: the bot asks, at the rung that made it ask, or a
 * live standing grant for its bot and kind answers for the operator.
 */
export type ApprovalDecision =
  | { asks: true; rung: 'kind' | 'bot' }
  | { asks: false; rung: 'kind'; grantId: string };

/**
 * Decide why a bot asks before an action. The first answer wins, so a live
 * standing grant answers at rung 1, and a kind other than `other` decides at
 * rung 1 and never reaches a later rung.
 *
 * @param input - The kind of action the question names, and the live standing
 *   grant the caller read for the bot and that kind, or null when there is none.
 * @returns The decision: asking at rung 1 or the bot fallback, or answered by the grant.
 */
export function decideApproval(input: { kind: ActionKind; grant?: { grantId: string } | null }): ApprovalDecision {
  // A grant names one bot and one kind, so it answers at the kind rung, before any later rung. The fallback kind is
  // never granted, because it covers every question the word lists cannot place.
  if (input.grant !== undefined && input.grant !== null && input.kind !== 'other') return { asks: false, rung: 'kind', grantId: input.grant.grantId };
  if (input.kind !== 'other') return { asks: true, rung: 'kind' };
  return { asks: true, rung: 'bot' };
}

// ───────────────────────────────────────────────────────────────────
// 4. SCOPE
// ───────────────────────────────────────────────────────────────────

/** True only for the two scopes an answer may grant. */
export function isGrantScope(value: unknown): value is GrantScope {
  return value === 'once' || value === 'deny';
}

/**
 * Resolve the scope an answer records. A refusal is never recorded as an
 * approval, so a NO reads as `deny` even when `once` was given.
 *
 * @param text - The answer as the operator typed it.
 * @param given - The scope the command line asked for, when it asked for one.
 * @returns The scope to record.
 */
export function grantScopeFor(text: string, given?: GrantScope | null): GrantScope {
  const answer = text.trim().toLowerCase();
  if ((NO_ANSWERS as readonly string[]).includes(answer)) return 'deny';
  return given ?? 'once';
}
