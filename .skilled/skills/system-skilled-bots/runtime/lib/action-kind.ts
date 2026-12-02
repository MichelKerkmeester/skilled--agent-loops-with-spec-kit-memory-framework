// ───────────────────────────────────────────────────────────────────
// MODULE: Action Kinds
// ───────────────────────────────────────────────────────────────────
//
// A bot that parks a question is asking to do something, and this module
// names which kind of thing, so the gate and the answer agree on what a
// delete is. The kinds come in a fixed order and the earliest kind found
// anywhere in the question wins, so a payment that also deletes reads as
// pay.

import type { Result } from './repo-config.js';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

// The order is the rule that ranks them: the first kind found wins.
/** The six kinds a question can name, in the order that ranks them. */
export const ACTION_KINDS = ['pay', 'credentials', 'delete', 'send', 'share', 'post'] as const;

/** The kind a question with no recognisable word falls back to. */
export const ACTION_KIND_FALLBACK = 'other' as const;

/** Every kind a grant may hold, with the fallback last. */
export const ALL_ACTION_KINDS = [...ACTION_KINDS, ACTION_KIND_FALLBACK] as const;

/** One kind of action a parked question asks for. */
export type ActionKind = (typeof ALL_ACTION_KINDS)[number];

/** The longest `action` a grant stores. */
export const ACTION_MAX = 120;

/** The words that name each kind, matched as whole words against a lower-cased question. */
export const ACTION_WORDS: Readonly<Record<(typeof ACTION_KINDS)[number], readonly string[]>> = {
  pay: [
    'pay', 'payment', 'buy', 'purchase', 'checkout', 'refund', 'transfer', 'payout', 'withdraw',
    'withdrawal', 'charge', 'order', 'invoice', 'payroll', 'subscribe', 'subscription', 'upgrade',
    'downgrade', 'plan change',
  ],
  credentials: [
    'password', 'passphrase', 'credential', 'credentials', 'two-factor', '2fa', 'api key',
    'secret key', 'access token', 'security setting', 'sign in as',
  ],
  delete: ['delete', 'trash', 'destroy', 'erase', 'purge', 'wipe', 'discard', 'remove', 'archive'],
  send: ['send', 'reply', 'forward', 'respond', 'notify', 'broadcast', 'invite', 'comment', 'message', 'email'],
  share: [
    'share', 'sharing', 'shared link', 'permission', 'permissions', 'collaborator', 'collaborators',
    'grant access', 'add people',
  ],
  post: ['post', 'publish', 'tweet', 'repost', 'release', 'go live'],
};

// ───────────────────────────────────────────────────────────────────
// 2. PATTERNS
// ───────────────────────────────────────────────────────────────────

const REGEX_METACHARACTERS = /[.*+?^${}()|[\]\\]/g;

/** The longest part of a declared kind a refusal detail repeats, so a long token never fills a log line. */
const DECLARED_DETAIL_MAX = 40;

/**
 * A declaration token, matched anywhere because a parked question is one line.
 * The value is one greedy run that stops at the next bracket of either kind, so
 * every scan ends at the next token and a line of many unclosed tokens still
 * reads in linear time. `declaredKinds` trims the value.
 */
const ACTION_TOKEN = /\[ACTION:([^\[\]\r\n]*)\]/gi;

function escapeMetacharacters(part: string): string {
  return part.replace(REGEX_METACHARACTERS, '\\$&');
}

/**
 * Build the whole-word pattern for one entry. A space in the entry makes it a
 * phrase, so its parts may be separated by one space or one hyphen. A hyphen
 * inside an entry stays literal.
 */
function wordPattern(entry: string): RegExp {
  const body = entry.split(' ').map(escapeMetacharacters).join('[ -]');
  return new RegExp(`(?<![a-z])${body}(?![a-z])`);
}

/** The prefixes a mention may carry before its first word, as in `resend`, `unpublish`, `autopay` and `crosspost`. */
const MENTION_PREFIX = '(?:(?:re|un|pre|over|under|auto|cross|non|micro|mis|co|up|sur|back|down)-?)?';

/** A stem shorter than this reads only as its whole word plus an ending, so `pay` never reads `payload`. */
const PREFIX_STEM_MIN = 4;

/**
 * What may come between the words of a phrase entry: one space or hyphen, or up
 * to two whole words, a word being any run without a space or hyphen, so `grant
 * them access`, `add 3 people` and `grant John's team access` read as the phrase.
 */
const PHRASE_GAP = '[ -](?:[^ -]+[ -]){0,2}';

/**
 * Build the mention form of one word of an entry. The stem is the word less a
 * final `e` or `y`. A stem of four letters or more matches any word that starts
 * with it, so `deletions`, `notification` and `transferring` read as the kind
 * their stem names. A shorter stem matches only its whole word plus an ending.
 * Either way the stem alone of a word ending in `e` or `y` never matches, so
 * `wip` and `eras` are not delete words.
 */
function mentionWord(word: string): string {
  const body = escapeMetacharacters(word);
  const trimmed = /[ey]$/.test(word);
  const stem = trimmed ? body.slice(0, -1) : body;
  if (stem.length >= PREFIX_STEM_MIN) return `${stem}[a-z]${trimmed ? '+' : '*'}`;
  if (word.endsWith('e')) return `${stem}(?:e(?:s|d)?|ing)`;
  if (word.endsWith('y')) return `(?:${body}(?:s|ed|ing)?|${stem}(?:ies|ied))`;
  // A short word ending in a consonant may double it before a past or a participle, as in `tipped`.
  return /[bcdfghjklmnpqrstvz]$/.test(word) ? `(?:${body}(?:s|es|ed|ing)?|${body}${body.slice(-1)}(?:ed|ing))` : `${body}(?:s|es|ed|ing)?`;
}

/**
 * Build the pattern that finds a mention of one entry: every word of the entry
 * in its mention form, with up to two words between them, and an optional
 * prefix before the first word, so `granting access`, `going live` and `grant
 * them access` read as the phrase they inflect.
 */
function mentionPattern(entry: string): RegExp {
  const body = entry.split(' ').map(mentionWord).join(PHRASE_GAP);
  return new RegExp(`(?<![a-z])${MENTION_PREFIX}${body}(?![a-z])`);
}

/**
 * Irregular forms no stem reaches, read exactly as written, with no prefix and
 * no ending, so `sent` never reads `present` or `sentence`. They count only
 * toward the kinds a question mentions, never toward its class.
 */
const MENTION_ONLY_FORMS: Readonly<Partial<Record<(typeof ACTION_KINDS)[number], readonly string[]>>> = {
  pay: [
    'paid', 'bought', 'withdrew', 'withdrawn', 'check out', 'checked out', 'checking out', 'checks out',
    'repaid', 'prepaid', 'overpaid', 'underpaid', 'rebought', 'payoff', 'buyout', 'buyback', 'payback', 'paydown',
  ],
  delete: ['wipeout'],
  send: ['sent', 'resent', 'unsent', 'missent', 'ship', 'ships', 'shipped'],
  post: ['went live', 'gone live', 'announce', 'announces', 'announced', 'announcing'],
};

/**
 * Action words the classifier does not list, and nouns whose stem changes, read
 * in mention form like a listed entry. They count only toward the kinds a
 * question mentions, so they only ever send a question to the operator.
 */
const MENTION_ONLY_WORDS: Readonly<Partial<Record<(typeof ACTION_KINDS)[number], readonly string[]>>> = {
  pay: ['wire', 'tip'],
  credentials: ['two factor', 'two-factor', 'apikey'],
  delete: ['drop', 'terminate', 'cancel', 'destruct', 'truncate', 'force push'],
  send: ['email', 'e-mail', 'response', 'notification', 'mail'],
  share: ['revoke', 'revocation', 'collaborat'],
  post: ['publication'],
};

const MENTION_PATTERNS = new Map<(typeof ACTION_KINDS)[number], readonly RegExp[]>(
  ACTION_KINDS.map(
    (kind) =>
      [
        kind,
        [
          ...ACTION_WORDS[kind].map(mentionPattern),
          ...(MENTION_ONLY_WORDS[kind] ?? []).map(mentionPattern),
          ...(MENTION_ONLY_FORMS[kind] ?? []).map(wordPattern),
        ],
      ] as const,
  ),
);

const ACTION_PATTERNS = new Map<(typeof ACTION_KINDS)[number], readonly RegExp[]>(
  ACTION_KINDS.map((kind) => [kind, ACTION_WORDS[kind].map(wordPattern)] as const),
);

/**
 * Listed words that still place a question in a kind but never earn it a
 * grant, because each has a common sense outside that kind: `in order to`,
 * moving a database, a phone charge, a version upgrade, releasing a lock.
 */
export const GRANT_EXCLUDED_WORDS: readonly string[] = ['order', 'transfer', 'charge', 'upgrade', 'release'];

const GRANT_PATTERNS = new Map<(typeof ACTION_KINDS)[number], readonly RegExp[]>(
  ACTION_KINDS.map((kind) => [kind, ACTION_WORDS[kind].filter((entry) => !GRANT_EXCLUDED_WORDS.includes(entry)).map(wordPattern)] as const),
);

// ───────────────────────────────────────────────────────────────────
// 3. CLASSIFY
// ───────────────────────────────────────────────────────────────────

/** Keep the question verbatim, including any declaration token, clipped to what a grant stores. */
export function clipAction(question: string): string {
  return question.slice(0, ACTION_MAX);
}

/** The stricter kind is the earlier one, so a declaration can raise a kind and never lower it. */
export function stricterKind(a: ActionKind, b: ActionKind): ActionKind {
  return ALL_ACTION_KINDS.indexOf(a) <= ALL_ACTION_KINDS.indexOf(b) ? a : b;
}

/**
 * Every kind whose word list the question's own words match, in the ladder's
 * order, with every declaration token stripped. A question that names two
 * kinds asks for two actions, so a reader can tell it from one that names one.
 *
 * @param question - The question as the bot parked it, declaration tokens included.
 * @returns The matching kinds, empty when no word list matches.
 */
export function matchedKinds(question: string): ActionKind[] {
  const text = question.replace(ACTION_TOKEN, ' ').toLowerCase();
  return ACTION_KINDS.filter((kind) => (ACTION_PATTERNS.get(kind) ?? []).some((pattern) => pattern.test(text)));
}

/**
 * Every kind a question mentions in any form of a listed word, in the ladder's
 * order, with every declaration token stripped. It reads wider than the
 * classifier, so a second kind named as `deletions`, `resend` or `granting
 * access` is still seen. The classifier itself is unchanged.
 *
 * @param question - The question as the bot parked it, declaration tokens included.
 * @returns The mentioned kinds, empty when no word list matches in any form.
 */
export function mentionedKinds(question: string): ActionKind[] {
  const text = question.replace(ACTION_TOKEN, ' ').toLowerCase();
  return ACTION_KINDS.filter((kind) => (MENTION_PATTERNS.get(kind) ?? []).some((pattern) => pattern.test(text)));
}

/**
 * Every kind a question's own words place it in through a word that may earn
 * a grant, so a question placed only by an excluded word goes to the operator.
 *
 * @param question - The question as the bot parked it, declaration tokens included.
 * @returns The kinds, in the ladder's order, empty when only excluded words or none match.
 */
export function grantKinds(question: string): ActionKind[] {
  const text = question.replace(ACTION_TOKEN, ' ').toLowerCase();
  return ACTION_KINDS.filter((kind) => (GRANT_PATTERNS.get(kind) ?? []).some((pattern) => pattern.test(text)));
}

/**
 * The kind the question's own words name, with every declaration token
 * stripped, so a reader can tell a kind the words reached from one only the
 * bot's declaration reached.
 *
 * @param question - The question as the bot parked it, declaration tokens included.
 * @returns The first kind whose word list matches, or `other` when none does.
 */
export function wordKind(question: string): ActionKind {
  return matchedKinds(question)[0] ?? ACTION_KIND_FALLBACK;
}

/**
 * Every kind the question declares, one per `[ACTION: <kind>]` token in the
 * order written, trimmed and lower-cased, so a reader can check each token and
 * not only the first.
 *
 * @param question - The question as the bot parked it.
 * @returns The declared values, empty when the question carries no token.
 */
export function declaredKinds(question: string): string[] {
  return [...question.matchAll(ACTION_TOKEN)].map((token) => (token[1] ?? '').trim().toLowerCase());
}

/**
 * Classify a parked question into the kind of action it asks for. Every token
 * is stripped before the scan, so a declaration's own words never feed the
 * word lists.
 *
 * @param question - The question as the bot parked it, declaration tokens included.
 * @returns The kind, or the refusal naming a declaration outside the seven or an unclosed one.
 */
export function classifyAction(question: string): Result<ActionKind> {
  const tokens = declaredKinds(question);
  // Every token is checked, so a later token outside the seven is refused as the first one is.
  const invalid = tokens.find((value) => !(ALL_ACTION_KINDS as readonly string[]).includes(value));
  if (invalid !== undefined) return { ok: false, reason: 'action-kind-invalid', detail: invalid.slice(0, DECLARED_DETAIL_MAX) };
  // An opener still there once every closed token is stripped is unclosed or nested, so it fails as an invalid token does.
  if (question.replace(ACTION_TOKEN, ' ').toLowerCase().includes('[action:')) return { ok: false, reason: 'action-kind-invalid', detail: 'unclosed' };
  // The strictest of every declared kind is the floor, so a later token raises it as the first one does.
  const declared: ActionKind | null = tokens.length > 0 ? (tokens as ActionKind[]).reduce((a, b) => stricterKind(a, b)) : null;

  const classified = wordKind(question);

  if (declared === null) return { ok: true, value: classified };
  // The declaration is a floor and never an override, so the stricter kind wins.
  return { ok: true, value: stricterKind(declared, classified) };
}
