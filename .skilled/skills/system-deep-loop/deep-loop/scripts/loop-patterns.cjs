// ───────────────────────────────────────────────────────────────────
// MODULE: Loop contract grammar shared by the runner and the goal lint
// ───────────────────────────────────────────────────────────────────
'use strict';

// The exit a loop takes when it stops making progress, keeping what is left.
const LOOP_EXIT_PATTERN = /\bno[- ]progress\b|\bstall(?:s|ed)?\b|\bfollow-?ups?\b|\b(?:stops?|halts?) and (?:asks?|escalates?|reports?)\b|\bremaining findings (?:go|are reported|are recorded)\b|\bthe review stops\b/iu;

const NUMBER_WORDS = Object.freeze({
  one: 1,
  two: 2,
  three: 3,
  four: 4,
  five: 5,
  six: 6,
  seven: 7,
  eight: 8,
  nine: 9,
  ten: 10,
  eleven: 11,
  twelve: 12,
  thirteen: 13,
  fourteen: 14,
  fifteen: 15,
  sixteen: 16,
  seventeen: 17,
  eighteen: 18,
  nineteen: 19,
  twenty: 20,
  thirty: 30,
  forty: 40,
  fifty: 50,
});

const ONE_TO_NINE = 'one|two|three|four|five|six|seven|eight|nine';
const SEPARATOR = '[\\s\\-\\u00ad\\u2010-\\u2015\\u2212\\ufe63\\uff0d]+';
const SUPPORTED_WORD = '(?:(?:twenty|thirty|forty|fifty)' + SEPARATOR + '(?:' + ONE_TO_NINE + ')|' + ONE_TO_NINE + '|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty)';
const SUPPORTED_NUMBER = new RegExp('^(?:\\d+|\\d{1,3}(?:,\\d{3})+|\\d{1,3}(?:[ \\u00a0\\u202f]\\d{3})+|' + SUPPORTED_WORD + ')$', 'i');

// Every number word, read or not, so a count the grammar cannot read is still
// found as the cap phrase and refused instead of letting a later phrase win.
const ANY_NUMBER_WORD = '(?:zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|hundred|thousand|million|billion|score|dozen)\\b';
// Digit groups split only at the joiner, so a long run of digits and spaces
// cannot be read two ways and the match stays fast.
const NUMBER_TOKEN = '(?:\\d+(?:\\.\\d+)*|' + ANY_NUMBER_WORD + ')';
const NUMBER_JOINER = '(?:' + SEPARATOR + '|\\s*[,/]\\s*)(?:and' + SEPARATOR + ')?';
const NUMBER_PHRASE = NUMBER_TOKEN + '(?:' + NUMBER_JOINER + NUMBER_TOKEN + ')*';
const PHRASE_START = '(?<![\\w\\-\\u2010-\\u2015.,\'\\u2018\\u2019\\u00b7`])';

// A cap counts how often a loop repeats. An iteration count bounds one run, so
// it is not a unit here. A round-type unit names the repeat itself, while a
// pass-type unit can also size the work inside one round, so a round-type
// count wins whenever the text writes one.
const ROUND_UNIT = '(?:review\\s+)?(?:rounds?|rotations?|cycles?|generations?)';
const PASS_UNIT = '(?:review\\s+)?(?:pass(?:es)?|re-?runs?|re-?reviews?)';

// A count followed by "per round" or a trailing "each" sizes one round, so it
// is skipped and the cap is the next count phrase.
const CAP_ROLE_GUARD = '(?!\\s+(?:per\\s|each(?:\\s*(?:[.,;:!?)\\n]|$)|\\s+(?:rounds?|rotations?|cycles?|generations?)\\b)))';
const ROUND_CAP_PATTERN = new RegExp(PHRASE_START + '(' + NUMBER_PHRASE + ')\\s+' + ROUND_UNIT + '\\b' + CAP_ROLE_GUARD, 'i');
const PASS_CAP_PATTERN = new RegExp(PHRASE_START + '(' + NUMBER_PHRASE + ')\\s+' + PASS_UNIT + '\\b' + CAP_ROLE_GUARD, 'i');
// A count written after a Cap: key is the declared cap, whatever its unit, so it
// wins over every other count phrase in the text.
const CAP_KEY_PATTERN = /\b(?:round\s+)?cap\s*:/i;
const CAP_BOUND = '(?:(?:at\\s+most|up\\s+to|no\\s+more\\s+than|not\\s+more\\s+than|(?:a\\s+)?max(?:imum)?(?:\\s+of)?)\\s+)?';
const KEYED_CAP_PATTERN = new RegExp('\\b(?:round\\s+)?cap\\s*:\\s*' + CAP_BOUND + '(' + NUMBER_PHRASE + ')\\s+(?:' + ROUND_UNIT + '|' + PASS_UNIT + ')\\b', 'i');
// Any round-type unit outside the loop shape word. When the text has one but no
// round-type count the grammar reads, the round count it meant is unreadable,
// so the text is refused rather than letting a pass count stand in for it.
const ANY_ROUND_UNIT_PATTERN = new RegExp('\\b(?:rounds?|rotations?|cycles?|generations?)\\b', 'i');
const LOOP_SHAPE_PATTERN = /\bloop\s*:\s*(?:list|rotation|graph)\b/gi;
// A round-type unit that names a counted repeat, not one used to size a single
// round such as "per round", "each rotation" or "the last round".
const SIZING_WORD = '(?:per|each|every|a|an|the|this|that|any|next|last|final|first|previous|current)';
const COUNTED_ROUND_UNIT_PATTERN = new RegExp('(?<!\\b' + SIZING_WORD + '[\\s-]+|/)\\b(?:rounds?|rotations?|cycles?|generations?)\\b', 'i');
const LAST_ROUND_PATTERN = new RegExp('\\b(?:round|generation|pass)\\s+(' + NUMBER_PHRASE + ')\\s+is\\s+the\\s+(?:last|final)\\b', 'i');

// The number a cap phrase names, or null when the phrase is not one the
// grammar reads: words past fifty-nine, decimals and mixed forms are refused.
function toCapNumber(raw) {
  const text = raw.trim();
  if (!SUPPORTED_NUMBER.test(text)) {
    return null;
  }
  if (/^\d/.test(text)) {
    return Number(text.replace(/\D/g, ''));
  }
  let total = 0;
  for (const part of text.toLowerCase().split(new RegExp(SEPARATOR))) {
    total += NUMBER_WORDS[part] || 0;
  }
  return total;
}

// The earliest match among the patterns, or null when none match.
function firstMatch(source, patterns) {
  let found = null;
  for (const pattern of patterns) {
    const match = pattern.exec(source);
    if (match && (found === null || match.index < found.index)) {
      // Where the unit word starts: a cap phrase ends with it, and the last-round
      // form begins with it.
      const unitIndex = pattern === LAST_ROUND_PATTERN ? match.index : match.index + match[0].length - /\S+$/.exec(match[0])[0].length;
      found = { index: match.index, phrase: match[1], unitIndex };
    }
  }
  return found;
}

// The cap the first Cap: key declares when the text has one, read only at that
// key. Otherwise the first round-type cap phrase, or the first pass-type phrase
// when the text names no round-type unit at all. Null when the text names none,
// when the first key or a round-type count cannot be read, when a counted
// round-type unit comes before the chosen phrase, or when the chosen phrase is
// not a number the grammar reads.
function findLoopCap(text) {
  const source = String(text);
  const key = CAP_KEY_PATTERN.exec(source);
  if (key) {
    const keyed = KEYED_CAP_PATTERN.exec(source.slice(key.index));
    return keyed === null || keyed.index !== 0 ? null : toCapNumber(keyed[1]);
  }
  const round = firstMatch(source, [ROUND_CAP_PATTERN, LAST_ROUND_PATTERN]);
  if (round !== null) {
    const counted = COUNTED_ROUND_UNIT_PATTERN.exec(source.replace(LOOP_SHAPE_PATTERN, (shape) => ' '.repeat(shape.length)));
    if (counted !== null && counted.index < round.unitIndex) {
      return null;
    }
    return toCapNumber(round.phrase);
  }
  if (ANY_ROUND_UNIT_PATTERN.test(source.replace(LOOP_SHAPE_PATTERN, ''))) {
    return null;
  }
  const found = firstMatch(source, [PASS_CAP_PATTERN]);
  return found === null ? null : toCapNumber(found.phrase);
}

module.exports = { LOOP_EXIT_PATTERN, findLoopCap };
