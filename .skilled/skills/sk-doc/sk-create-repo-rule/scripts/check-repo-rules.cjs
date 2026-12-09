#!/usr/bin/env node
// ───────────────────────────────────────────────────────────────────
// MODULE: Repo rules corpus checker
// ───────────────────────────────────────────────────────────────────
// The reply rules are hand-maintained and ordinary link checkers walk other
// roots, so nothing else reads the rule bodies. One report keeps phrases,
// structure, body links and firing conditions in agreement, so drift fails here
// instead of surfacing later as a rule that points at a file that is gone. The
// generated cards are what a session actually receives, so each committed card
// must equal the one its rule renders today.
'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const fs = require('node:fs');
const path = require('node:path');
const { exitIfValidationOff } = require('../../shared/scripts/validation-switch.cjs');
const { renderCard, locateRules, notFoundMessage, CARDS_DIR } = require('./build-rule-cards.cjs');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const TAG = '[repo-rules-check]';
const LINE_LIMIT = 250;
const NAME_WIDTH = 19;
const REQUIRED_KEYS = [
  'title',
  'description',
  'trigger_phrases',
  'importance_tier',
  'contextType',
  'version'
];

// ─────────────────────────────────────────────────────────────────────────────
// 3. HELPERS
// ─────────────────────────────────────────────────────────────────────────────

// `--root <dir>` points the checker at another tree, such as a test fixture.
function parseRootArg(argv) {
  const index = argv.indexOf('--root');
  return index !== -1 && argv[index + 1] ? path.resolve(argv[index + 1]) : null;
}

// An unknown flag must fail loudly rather than fall back to a default run. A
// token is an option only when it stands in option position: the token after
// `--root` is that option's value, even when it begins with `--`.
function findUnknownOption(argv) {
  for (let index = 0; index < argv.length; index += 1) {
    const token = argv[index];
    if (token === '--root') {
      index += 1;
      continue;
    }
    if (token.startsWith('-')) return token;
  }
  return null;
}

// Count displayed lines; a single trailing newline is a terminator, not a line.
function lineCount(content) {
  const lines = content.split(/\r\n|\r|\n/u);
  if (lines.length > 0 && lines[lines.length - 1] === '') lines.pop();
  return lines.length;
}

function frontmatterRange(lines) {
  if (lines[0] === undefined || lines[0].trim() !== '---') return null;
  for (let index = 1; index < lines.length; index += 1) {
    if (lines[index].trim() === '---') return { start: 1, end: index };
  }
  return null;
}

function parseTriggerPhrases(lines, range) {
  const phrases = [];
  if (range === null) return phrases;
  let inList = false;
  for (let index = range.start; index < range.end; index += 1) {
    const line = lines[index];
    if (/^trigger_phrases\s*:/u.test(line)) {
      inList = true;
      continue;
    }
    if (!inList) continue;
    const item = line.match(/^\s+-\s+(.*)$/u);
    if (item === null) break;
    const value = item[1].trim().replace(/^"(.*)"$/u, '$1').replace(/^'(.*)'$/u, '$1').trim();
    if (value !== '') phrases.push(value);
  }
  return phrases;
}

function parseTopLevelKeys(lines, range) {
  const keys = new Set();
  if (range === null) return keys;
  for (let index = range.start; index < range.end; index += 1) {
    const match = lines[index].match(/^([A-Za-z_][A-Za-z0-9_]*)\s*:/u);
    if (match !== null) keys.add(match[1]);
  }
  return keys;
}

function extractLinks(text) {
  const links = [];
  const pattern = /\]\(([^)]+)\)/gu;
  let match = pattern.exec(text);
  while (match !== null) {
    links.push(match[1].trim());
    match = pattern.exec(text);
  }
  return links;
}

function normalizeTarget(target) {
  const withoutAnchor = target.split('#')[0];
  try {
    return decodeURIComponent(withoutAnchor);
  } catch {
    return withoutAnchor;
  }
}

function isExternal(target) {
  return /^[a-z][a-z0-9+.-]*:/iu.test(target);
}

function summarize(problems) {
  const shown = problems.slice(0, 4).join('; ');
  const extra = problems.length > 4 ? ` (+${problems.length - 4} more)` : '';
  return `${shown}${extra}`;
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ─────────────────────────────────────────────────────────────────────────────

function loadContext(root, rulesDir) {
  // The folder's own README orients a reader and holds no rule, so it is not checked as one.
  const rules = fs
    .readdirSync(path.join(root, rulesDir))
    .filter((name) => name.endsWith('.md') && name.toLowerCase() !== 'readme.md')
    .sort()
    .map((name) => {
      const content = fs.readFileSync(path.join(root, rulesDir, name), 'utf8');
      const lines = content.split(/\r\n|\r|\n/u);
      const range = frontmatterRange(lines);
      const bodyStart = range === null ? 0 : range.end + 1;
      const body = lines.slice(bodyStart);
      return {
        name,
        content,
        lines: lineCount(content),
        phrases: parseTriggerPhrases(lines, range),
        keys: parseTopLevelKeys(lines, range),
        dividers: body.filter((line) => line.trim() === '---').length,
        sections: body.filter((line) => /^##\s+\d+\./u.test(line)).length,
        body,
        bodyStartLine: bodyStart + 1
      };
    });

  return { root, rulesDir, rules };
}

// 1. No trigger phrase is claimed by two different rule files.
function checkTriggerPhraseUniqueness(context) {
  const owners = new Map();
  for (const rule of context.rules) {
    for (const phrase of rule.phrases) {
      const key = phrase.toLowerCase();
      if (!owners.has(key)) owners.set(key, new Set());
      owners.get(key).add(rule.name);
    }
  }
  const collisions = [];
  for (const [phrase, files] of owners) {
    if (files.size > 1) collisions.push(`"${phrase}" in ${[...files].join(', ')}`);
  }
  return {
    ok: collisions.length === 0,
    detail: collisions.length === 0
      ? `phrases=${owners.size} collisions=0`
      : summarize(collisions)
  };
}

// 2. No rule file exceeds the hard line ceiling.
function checkLineCeiling(context) {
  const offenders = context.rules
    .filter((rule) => rule.lines > LINE_LIMIT)
    .map((rule) => `${rule.name}: ${rule.lines} lines`);
  const longest = context.rules.reduce((max, rule) => Math.max(max, rule.lines), 0);
  return {
    ok: offenders.length === 0,
    detail: offenders.length === 0
      ? `max=${longest} limit=${LINE_LIMIT}`
      : summarize(offenders)
  };
}

// 3. Every rule carries the six-key frontmatter contract.
function checkFrontmatterKeys(context) {
  const missing = [];
  for (const rule of context.rules) {
    const absent = REQUIRED_KEYS.filter((key) => !rule.keys.has(key));
    if (absent.length > 0) missing.push(`${rule.name}: missing ${absent.join(', ')}`);
  }
  return {
    ok: missing.length === 0,
    detail: missing.length === 0
      ? `files=${context.rules.length} keys=${REQUIRED_KEYS.length}`
      : summarize(missing)
  };
}

// 4. Dividers equal numbered sections in each body after the frontmatter.
function checkDividerParity(context) {
  const offenders = context.rules
    .filter((rule) => rule.dividers !== rule.sections)
    .map((rule) => `${rule.name}: ${rule.dividers} dividers vs ${rule.sections} sections`);
  return {
    ok: offenders.length === 0,
    detail: offenders.length === 0
      ? `files=${context.rules.length}`
      : summarize(offenders)
  };
}

// 5. Every link inside a rule body resolves, relative to the rules directory.
function checkRuleLinks(context) {
  const problems = [];
  let links = 0;
  for (const rule of context.rules) {
    rule.body.forEach((line, index) => {
      for (const link of extractLinks(line)) {
        const target = normalizeTarget(link);
        if (isExternal(target)) continue;
        links += 1;
        if (!fs.existsSync(path.resolve(context.root, context.rulesDir, target))) {
          problems.push(`${rule.name}: line ${rule.bodyStartLine + index}: unresolved ${target}`);
        }
      }
    });
  }
  return {
    ok: problems.length === 0,
    detail: problems.length === 0
      ? `files=${context.rules.length} links=${links} all resolve`
      : summarize(problems)
  };
}

// 6. Every rule declares at least one firing condition, or it can never be reached.
function checkFiresWhenSections(context) {
  const problems = [];
  for (const rule of context.rules) {
    const start = rule.body.findIndex((line) => /^##\s+Fires when\s*$/u.test(line));
    if (start === -1) {
      problems.push(`${rule.name}: no "## Fires when" section`);
      continue;
    }
    let items = 0;
    for (let index = start + 1; index < rule.body.length; index += 1) {
      const line = rule.body[index];
      if (/^##\s/u.test(line)) break;
      if (/^\s*(?:[-*+]|\d+[.)])\s+\S/u.test(line)) items += 1;
    }
    if (items === 0) problems.push(`${rule.name}: empty "## Fires when" section`);
  }
  return {
    ok: problems.length === 0,
    detail: problems.length === 0
      ? `files=${context.rules.length} all declare firing conditions`
      : summarize(problems)
  };
}

// 7. Every committed card equals the card its rule renders now. A card is a
// verbatim copy, so any difference is a rule edit nobody regenerated, a card
// left behind by a removed rule, or a rule whose card was never built. A corpus
// without a cards directory has opted out of cards and passes.
function checkCardSync(context) {
  const cardsDirAbs = path.join(context.root, context.rulesDir, CARDS_DIR);
  if (!fs.existsSync(cardsDirAbs) || !fs.statSync(cardsDirAbs).isDirectory()) {
    return { ok: true, detail: 'no cards directory' };
  }
  const present = new Set(fs
    .readdirSync(cardsDirAbs, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith('.md'))
    .map((entry) => entry.name));
  const problems = [];
  const ruleNames = new Set();
  for (const rule of context.rules) {
    ruleNames.add(rule.name);
    let expected;
    try {
      expected = renderCard(rule.name, rule.content);
    } catch (error) {
      problems.push(`${CARDS_DIR}/${rule.name}: cannot render (${error.message})`);
      continue;
    }
    if (!present.has(rule.name)) {
      problems.push(`${CARDS_DIR}/${rule.name}: missing`);
    } else if (fs.readFileSync(path.join(cardsDirAbs, rule.name), 'utf8') !== expected) {
      problems.push(`${CARDS_DIR}/${rule.name}: drifted from its rule`);
    }
  }
  for (const name of [...present].sort()) {
    if (!ruleNames.has(name)) problems.push(`${CARDS_DIR}/${name}: orphaned, no rule backs it`);
  }
  return {
    ok: problems.length === 0,
    detail: problems.length === 0
      ? `cards=${present.size} every card matches its rule`
      : problems.join('; ')
  };
}

const CHECKS = [
  ['phrase uniqueness', checkTriggerPhraseUniqueness],
  ['line ceiling', checkLineCeiling],
  ['frontmatter keys', checkFrontmatterKeys],
  ['divider parity', checkDividerParity],
  ['rule links', checkRuleLinks],
  ['fires-when sections', checkFiresWhenSections],
  ['card sync', checkCardSync]
];

function main() {
  const argv = process.argv.slice(2);
  const unknown = findUnknownOption(argv);
  if (unknown !== null) {
    console.error(`check-repo-rules.cjs: unknown option: ${unknown}`);
    console.error('usage: check-repo-rules.cjs [--root <dir>]');
    return 2;
  }
  exitIfValidationOff('check-repo-rules.cjs');
  const rootArg = parseRootArg(argv);
  const located = locateRules(rootArg, __dirname);
  if (located === null) {
    console.error(`${TAG} ERROR: ${notFoundMessage(rootArg, __dirname)}`);
    return 2;
  }

  const context = loadContext(located.root, located.rulesDir);
  let failed = 0;
  CHECKS.forEach(([name, run], index) => {
    const result = run(context);
    if (!result.ok) failed += 1;
    const verdict = result.ok ? 'PASS' : 'FAIL';
    console.log(`${TAG} ${index + 1}/${CHECKS.length} ${verdict} ${name.padEnd(NAME_WIDTH)} - ${result.detail}`);
  });

  const passed = CHECKS.length - failed;
  console.log(`${TAG} RESULT: ${failed === 0 ? 'PASSED' : 'FAILED'} (${passed}/${CHECKS.length} checks)`);
  return failed === 0 ? 0 : 1;
}

if (require.main === module) {
  try {
    process.exitCode = main();
  } catch (error) {
    console.error(`${TAG} ERROR: ${error.message}`);
    process.exitCode = 2;
  }
}
