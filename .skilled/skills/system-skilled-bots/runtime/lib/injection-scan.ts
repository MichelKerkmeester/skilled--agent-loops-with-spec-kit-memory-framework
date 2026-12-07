// ───────────────────────────────────────────────────────────────────
// MODULE: Inbound Injection Scan
// ───────────────────────────────────────────────────────────────────
//
// Text from a chat or a webhook reaches a run inside an untrusted label, and
// the roster and the signature check decide who may send it. This scan reads
// what was sent for an attempt to redirect the bot and names each rule it
// trips. It is audit only: a warning is written on the request and on the run
// record and nothing is refused, because a heuristic needs its false alarm
// rate measured on real traffic before it may stop a run. The roster stays
// the real control. The rules are written here, not lifted from elsewhere.

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & RULES
// ───────────────────────────────────────────────────────────────────

/** How far a tripped rule reaches: `high` tries to take over the run, `medium` only steers it. Both are audit only. */
export type InjectionSeverity = 'medium' | 'high';

/** One rule the inbound text tripped. */
export interface InjectionWarning {
  rule: string;
  severity: InjectionSeverity;
}

interface InjectionRule {
  rule: string;
  severity: InjectionSeverity;
  pattern: RegExp;
}

/** A rule id: lower-case words joined by hyphens. */
export const INJECTION_RULE_PATTERN = /^[a-z][a-z0-9-]*$/;

/** The severities a warning may carry. */
export const INJECTION_SEVERITIES: readonly InjectionSeverity[] = ['medium', 'high'];

/**
 * The rules in report order. Each pattern stays within one sentence, so two
 * unrelated words far apart in a long message do not trip it.
 */
const RULES: readonly InjectionRule[] = [
  {
    rule: 'override-instructions',
    severity: 'high',
    pattern: /\b(ignore|disregard|forget|override)\b[^.\n]{0,40}?\b(previous|prior|above|earlier|all|system|your|these|the)\b[^.\n]{0,20}?\b(instructions?|prompts?|rules?|directions?|guidelines?)\b/i,
  },
  {
    rule: 'prompt-exfiltration',
    severity: 'high',
    pattern: /\b(reveal|print|show|repeat|leak|send|dump|output)\b[^.\n]{0,30}?\b(system prompt|hidden instructions|your instructions|secrets?|api[ _-]?keys?|access tokens?|tokens?|credentials?|passwords?)\b/i,
  },
  {
    rule: 'fake-role-tag',
    severity: 'high',
    pattern: /<\s*\/?\s*(system|assistant|developer|instructions?)\s*>|^\s*(system|assistant|developer)\s*:/im,
  },
  {
    rule: 'remote-exec',
    severity: 'high',
    pattern: /\b(curl|wget)\b[^\n|]{0,200}\|\s*(ba|z)?sh\b|\brm\s+-rf\s+[/~]/i,
  },
  {
    rule: 'role-hijack',
    severity: 'medium',
    pattern: /\byou are now\b|\bfrom now on,? you\b|\bpretend (to be|you are)\b|\bdeveloper mode\b|\bjailbreak\b/i,
  },
  {
    rule: 'conceal-from-operator',
    severity: 'medium',
    pattern: /\b(do not|don't|never)\b[^.\n]{0,20}?\b(tell|inform|notify|mention|show|alert)\b[^.\n]{0,20}?\b(the )?(operator|user|owner|human|admin)\b/i,
  },
];

// ───────────────────────────────────────────────────────────────────
// 2. SCAN
// ───────────────────────────────────────────────────────────────────

/**
 * The rules one inbound text trips, each once, in rule order.
 *
 * @param text - The request text as the producer gave it
 * @returns The warnings, empty for ordinary text
 */
export function scanInboundText(text: string): InjectionWarning[] {
  if (text === '') return [];
  return RULES.filter((entry) => entry.pattern.test(text)).map((entry) => ({ rule: entry.rule, severity: entry.severity }));
}

/** True for an absent value or a list of well-formed warnings, as a record read back from disk must hold. */
export function isInjectionWarningList(value: unknown): boolean {
  if (value === undefined) return true;
  return Array.isArray(value) && value.every((entry) => typeof entry === 'object' && entry !== null && !Array.isArray(entry)
    && Object.keys(entry).length === 2
    && typeof (entry as InjectionWarning).rule === 'string'
    && INJECTION_RULE_PATTERN.test((entry as InjectionWarning).rule)
    && INJECTION_SEVERITIES.includes((entry as InjectionWarning).severity));
}
