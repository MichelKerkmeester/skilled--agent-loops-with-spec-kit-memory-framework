// ───────────────────────────────────────────────────────────────────
// MODULE: score-fanout-pairs
// ───────────────────────────────────────────────────────────────────
'use strict';

/**
 * Census recorded fan-out lineage registries: report the near-line and
 * cross-body candidate pairs, the merge's own decision on each and the
 * operator's labeled pairs under both dedup settings. No run makes a model
 * call, and a run writes a file only when asked for a pair sheet.
 */

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { spawnSync } = require('node:child_process');
const { parseArgs } = require('node:util');

// The merge itself is the oracle: the census must agree with the rule that
// actually ships, so it calls the merge's exported functions rather than
// keeping a second copy of the collapse rule here.
const { mergeResearchRegistries, mergeReviewRegistries } = require('./fanout-merge.cjs');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

// Registry file a settled lineage is expected to have written, per loop. Research also
// has a legacy name read only as a fallback, so either name counts as the lineage's
// registry; the order below is that reader's own probe order.
const LINEAGE_REGISTRY_FILES = {
  research: ['findings-registry.json', 'deep-research-findings-registry.json'],
  review: ['deep-review-findings-registry.json'],
};

// The findings field each loop's registry aggregates. Reading one loop's field for
// the other would report every lineage that did register findings as empty.
const LINEAGE_REGISTRY_FINDINGS_FIELDS = {
  research: 'keyFindings',
  review: 'openFindings',
};

// The same-body title-overlap band the census calls near-line. It brackets the
// merge's own single collapse threshold, so the census records both the restatements
// the merge collapses and the near misses whose titles have drifted apart.
const NEAR_LINE_MIN_OVERLAP = 0.05;
const NEAR_LINE_MAX_OVERLAP = 0.30;

// Two different bodies never share a body key, so the merge cannot see a problem
// stated twice in different words; this is the text overlap at which the census
// records that pair as a cross-body candidate.
const CROSS_BODY_MIN_OVERLAP = 0.5;

// The label floors: below either count the comparison cannot open, because a
// gain needs enough labeled pairs on each class for its tails to mean anything.
const LABEL_GATE = 40;
const CROSS_BODY_LABEL_GATE = 10;

// The sheet is what one operator fills by hand, so each class is capped; the
// first by hash keeps the sample the same for the same corpus.
const SHEET_PER_CLASS = 60;

// A baseline already right on more than nine pairs in ten leaves no headroom to
// show a gain; the comparison stays strict so exactly ninety percent still
// opens the gate.
const HEADROOM = 0.9;

// Stopwords stripped before titles are compared, copied from the merge's own list so
// the census scores titles exactly as the collapse does.
const TITLE_STOPWORDS = new Set([
  'a', 'an', 'the', 'in', 'on', 'at', 'to', 'of', 'for', 'and', 'or', 'with', 'without',
  'is', 'are', 'was', 'were', 'be', 'no', 'not', 'so', 'that', 'this', 'it', 'its', 'as',
  'by', 'from', 'into', 'after', 'before', 'when', 'where', 'which', 'has', 'have',
]);

// The zero-call comparator the baseline reports beside the merge: the text
// overlap at which two findings read as one problem with no model call.
const LEXICAL_JACCARD_AT = 0.4;

// ─────────────────────────────────────────────────────────────────────────────
// 3. CENSUS
// ─────────────────────────────────────────────────────────────────────────────

/**
 * List every tracked file under a repository root.
 *
 * The census judges the published corpus, not a working tree that may hold
 * scratch registries no run ever committed, so it asks git for the tracked set.
 * A repository git cannot read is a census over nothing rather than a crash.
 *
 * @param {string} root - Repository root the walk runs under
 * @param {Function} [run] - spawnSync-shaped runner, injected in tests
 * @returns {string[]} Repo-relative tracked paths, sorted; empty on a git failure
 */
function listTrackedFiles(root, run = spawnSync) {
  // The repository's path list exceeds the 1 MB spawnSync default, whose ENOBUFS would read as no files.
  const result = run('git', ['ls-files', '-z'], { cwd: root, encoding: 'utf8', maxBuffer: 268435456 });
  if (!result || result.error || result.status !== 0 || typeof result.stdout !== 'string') {
    return [];
  }
  return result.stdout.split('\0').filter((entry) => entry !== '').sort();
}

/**
 * Group the tracked lineage registries into the runs that produced them.
 *
 * A run is one fan-out, laid out as `<runDir>/<loop>/lineages/<label>/<registry>`.
 * A run with fewer than two lineages never had a merge to shadow. One lineage that
 * wrote both research registry names is still one lineage: the names are two
 * spellings of one registry, and keeping both would pair a lineage with itself.
 *
 * @param {string} root - Repository root the tracked paths are relative to
 * @param {Object} [deps] - Injected collaborators
 * @param {Function} [deps.listTracked] - Returns the tracked path list
 * @returns {Array<Object>} Runs with 2+ lineages, each `{key, loop, runDir, lineages}`
 */
function walkRuns(root, { listTracked } = {}) {
  const tracked = typeof listTracked === 'function' ? listTracked() : listTrackedFiles(root);
  const runsByKey = new Map();
  for (const relPath of tracked) {
    const parts = relPath.split('/');
    const registryFile = parts[parts.length - 1];
    const label = parts[parts.length - 2];
    const loop = parts[parts.length - 4];
    if (parts[parts.length - 3] !== 'lineages' || !label) continue;
    const registryFiles = LINEAGE_REGISTRY_FILES[loop];
    if (!Array.isArray(registryFiles) || !registryFiles.includes(registryFile)) continue;
    const runDir = parts.slice(0, parts.length - 4).join('/');
    if (!runDir) continue;
    const key = `${loop}:${runDir}`;
    if (!runsByKey.has(key)) runsByKey.set(key, { key, loop, runDir, byLabel: new Map() });
    const byLabel = runsByKey.get(key).byLabel;
    const rank = registryFiles.indexOf(registryFile);
    const previous = byLabel.get(label);
    const previousRank = previous ? registryFiles.indexOf(previous.split('/').pop()) : -1;
    // The contract puts the canonical name first and the fallback second, so a
    // stale fallback copy can never stand in for the live registry.
    if (previous && previousRank <= rank) continue;
    byLabel.set(label, relPath);
  }
  return [...runsByKey.values()]
    .map((run) => ({
      key: run.key,
      loop: run.loop,
      runDir: run.runDir,
      lineages: [...run.byLabel.entries()]
        .sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0))
        .map(([label, registry]) => ({ label, registry })),
    }))
    .filter((run) => run.lineages.length >= 2)
    .sort((left, right) => (left.key < right.key ? -1 : left.key > right.key ? 1 : 0));
}

/**
 * Read one lineage registry's findings.
 *
 * An unreadable or malformed registry cannot evidence a pair, and one bad file
 * must not sink a census over hundreds of runs, so it reads as a lineage that
 * registered nothing, the same treatment the run-time census gives it.
 *
 * @param {string} root - Repository root the registry path is relative to
 * @param {string} loop - `research` or `review`
 * @param {string} registry - Repo-relative registry path
 * @returns {Array<Object>} Findings that carry an identity, in registry order
 */
function findingsOf(root, loop, registry) {
  const field = LINEAGE_REGISTRY_FINDINGS_FIELDS[loop];
  if (typeof field !== 'string') return [];
  let parsed;
  try {
    parsed = JSON.parse(fs.readFileSync(path.join(root, registry), 'utf8'));
  } catch {
    return [];
  }
  const rows = parsed && Array.isArray(parsed[field]) ? parsed[field] : [];
  return rows.filter((finding) => findingId(loop, finding) !== null);
}

/**
 * The identity the merge keys a finding by: its own id, or its title when the
 * producer left the id off. The merge accepts either as the key, so the census
 * reads them the same way; otherwise a title-only finding would be nameless on
 * one side and named on the other, and the two sides would judge different pairs.
 *
 * @param {string} loop - `research` or `review`
 * @param {Object} finding - One registry finding
 * @returns {string|null} The id, the title fallback, or null when neither exists
 */
function findingId(loop, finding) {
  if (!finding || typeof finding !== 'object') return null;
  const id = loop === 'review' ? finding.findingId : finding.id;
  return (id || finding.title) || null;
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. SELECTION
// ─────────────────────────────────────────────────────────────────────────────

// The merge's own stable serializer and text normalizer, copied with the body key
// below so the census reads a finding exactly as the merge reads it. A local variant
// would make the shadow record measure a different rule than the one it shadows.
function stableValue(value) {
  if (Array.isArray(value)) {
    return value.map(stableValue);
  }
  if (value && typeof value === 'object') {
    const sorted = {};
    for (const key of Object.keys(value).sort()) {
      sorted[key] = stableValue(value[key]);
    }
    return sorted;
  }
  return value;
}

function stableStringify(value) {
  return JSON.stringify(stableValue(value));
}

function normalizeSortText(value) {
  return typeof value === 'string' ? value.trim().toLowerCase().replace(/\s+/g, ' ') : '';
}

// The merge's identity for the rare finding whose body and title are both empty: its
// content identity with the merge's own annotations stripped, so annotating a finding
// never moves its key. `_lineage` joins that strip list because the census attaches it,
// and a marker the census added must not change the key the census computes.
function contentIdentityKey(record) {
  const durableText = [
    record.title,
    record.summary,
    record.description,
    record.finding,
    record.question,
    record.direction,
  ].map(normalizeSortText).filter(Boolean).join('\u0001');
  return durableText || stableStringify({
    ...record,
    _conflictOf: undefined,
    _conflict_id: undefined,
    _conflicts: undefined,
    _lineages: undefined,
    _lineage: undefined,
    severity: undefined,
    status: undefined,
  });
}

// The fields, in the merge's own order, whose normalized text makes up a finding's
// durable body.
function durableBodyText(record) {
  return [
    record.summary,
    record.description,
    record.finding,
    record.question,
    record.direction,
  ].map(normalizeSortText).filter(Boolean).join('\u0001');
}

/**
 * The body identity the merge keys a finding by, copied from its own
 * `nearDuplicateContentKey`: the durable body fields joined, else the content identity.
 *
 * The census must see the same body key the merge collapses on, so this is the merge's
 * function rather than a second implementation; the two change together.
 *
 * @param {Object} record - One registry finding
 * @returns {string} Joined durable body text, or the content identity
 */
function bodyKey(record) {
  return durableBodyText(record) || contentIdentityKey(record);
}

function contentTokens(text) {
  const raw = typeof text === 'string' ? text : '';
  return new Set(normalizeSortText(raw).split(/[^a-z0-9]+/).filter((token) => token && !TITLE_STOPWORDS.has(token)));
}

/**
 * The content tokens of a finding's title: lowercased words with the stopwords
 * stripped, as the merge tokenizes titles before measuring their overlap.
 *
 * @param {Object} record - One registry finding
 * @returns {Set<string>} The title's content tokens
 */
function titleTokens(record) {
  const raw = record && typeof record.title === 'string' ? record.title : '';
  return contentTokens(raw);
}

/**
 * Jaccard overlap of two token sets, as the merge measures title overlap.
 *
 * Two empty sets score 1 and one empty set scores 0: with no title tokens there is no
 * signal to tell the findings apart, which is how the merge reads a title-less pair.
 *
 * @param {Set<string>} aTokens - One token set
 * @param {Set<string>} bTokens - The other token set
 * @returns {number} Shared tokens over union, 1 when both sets are empty
 */
function overlap(aTokens, bTokens) {
  if (aTokens.size === 0 && bTokens.size === 0) return 1;
  if (aTokens.size === 0 || bTokens.size === 0) return 0;
  let shared = 0;
  for (const token of aTokens) if (bTokens.has(token)) shared += 1;
  const union = aTokens.size + bTokens.size - shared;
  return union === 0 ? 1 : shared / union;
}

/**
 * The text a model reads for one finding, the durable signal first: its body text,
 * else its title, else the record's own JSON so a caller always has text.
 *
 * @param {Object} record - One registry finding
 * @returns {string} Body text, title, or the stringified record
 */
function findingText(record) {
  const body = durableBodyText(record);
  if (body) return body;
  const title = record && typeof record.title === 'string' ? record.title : '';
  return title || JSON.stringify(record);
}

/**
 * The overlap the census falls back to when a title cannot carry the signal: the
 * title overlap when both findings have title tokens, else the overlap of the text a
 * model would read for them.
 *
 * @param {Object} a - One finding
 * @param {Object} b - The other finding
 * @returns {number} Jaccard overlap of the chosen text
 */
function titleOrTextOverlap(a, b) {
  const aTitleTokens = titleTokens(a);
  const bTitleTokens = titleTokens(b);
  if (aTitleTokens.size > 0 && bTitleTokens.size > 0) return overlap(aTitleTokens, bTitleTokens);
  return overlap(contentTokens(findingText(a)), contentTokens(findingText(b)));
}

/**
 * Class a pair of findings from two lineages, or null when neither class fits.
 *
 * Near-line is the same-body class: one body identity and a title overlap inside the
 * band, which brackets the merge's own single collapse threshold so the record holds
 * both the pairs the merge collapses and the near misses it does not. Cross-body is
 * the pair a body-only key never sees: two different bodies whose text still points
 * at one problem.
 *
 * @param {Object} a - One finding
 * @param {Object} b - The other finding
 * @returns {'near-line'|'cross-body'|null} The pair's class
 */
function classifyPair(a, b) {
  if (bodyKey(a) === bodyKey(b)) {
    const titleScore = overlap(titleTokens(a), titleTokens(b));
    return titleScore >= NEAR_LINE_MIN_OVERLAP && titleScore < NEAR_LINE_MAX_OVERLAP ? 'near-line' : null;
  }
  return titleOrTextOverlap(a, b) >= CROSS_BODY_MIN_OVERLAP ? 'cross-body' : null;
}

/**
 * The stable identity of one candidate pair.
 *
 * A pair must key the same whichever lineage is read first, so the two sides are
 * ordered by lineage label and then by finding id; the sheet, the label file and the
 * merge oracle all join on this string.
 *
 * @param {string} loop - `research` or `review`
 * @param {string} runDir - Run directory relative to the repository root
 * @param {Object} a - One finding, carrying its lineage label as `_lineage`
 * @param {Object} b - The other finding, carrying its lineage label as `_lineage`
 * @returns {string} `<loop>:<runDir>#<label>@<id>|<label>@<id>`
 */
function pairKey(loop, runDir, a, b) {
  const sides = [
    { label: a && typeof a._lineage === 'string' ? a._lineage : '', id: findingId(loop, a) ?? '' },
    { label: b && typeof b._lineage === 'string' ? b._lineage : '', id: findingId(loop, b) ?? '' },
  ];
  sides.sort((left, right) => {
    if (left.label !== right.label) return left.label < right.label ? -1 : 1;
    if (left.id === right.id) return 0;
    return left.id < right.id ? -1 : 1;
  });
  return `${loop}:${runDir}#${sides[0].label}@${sides[0].id}|${sides[1].label}@${sides[1].id}`;
}

/**
 * Hash text or bytes with SHA-256.
 *
 * @param {string|Buffer} input - Text or bytes to hash
 * @returns {string} Lowercase hex digest
 */
function sha256Hex(input) {
  return crypto.createHash('sha256').update(input).digest('hex');
}

/**
 * Classify every finding pair that spans two lineages of a run.
 *
 * A pair inside one lineage is no candidate: the merge folds a lineage's own rows into
 * one stream, and only a second lineage gives it a cross-lineage collapse to shadow.
 * Every surviving pair carries both findings with their lineage labels, the texts the
 * merge compares and the key the sheet and the labels join on, so each later consumer
 * reads one record shape.
 *
 * @param {string} root - Repository root the registries are relative to
 * @param {Object} [deps] - Injected collaborators, as `walkRuns` takes
 * @returns {{'near-line': Array<Object>, 'cross-body': Array<Object>}} Classed pairs per kind, each `{key, loop, runDir, kind, la, a, lb, b, textA, textB}`
 */
function selectCandidates(root, deps = {}) {
  const byKind = { 'near-line': [], 'cross-body': [] };
  for (const run of walkRuns(root, deps)) {
    const lineages = run.lineages.map((lineage) => ({
      label: lineage.label,
      findings: findingsOf(root, run.loop, lineage.registry),
    }));
    for (let left = 0; left < lineages.length; left += 1) {
      for (let right = left + 1; right < lineages.length; right += 1) {
        const aLineage = lineages[left];
        const bLineage = lineages[right];
        for (const a of aLineage.findings) {
          for (const b of bLineage.findings) {
            const kind = classifyPair(a, b);
            if (kind === null) continue;
            const markedA = { ...a, _lineage: aLineage.label };
            const markedB = { ...b, _lineage: bLineage.label };
            byKind[kind].push({
              key: pairKey(run.loop, run.runDir, markedA, markedB),
              loop: run.loop,
              runDir: run.runDir,
              kind,
              la: aLineage.label,
              a: markedA,
              lb: bLineage.label,
              b: markedB,
              textA: findingText(a),
              textB: findingText(b),
            });
          }
        }
      }
    }
  }
  return byKind;
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. MERGE ORACLE
// ─────────────────────────────────────────────────────────────────────────────

/**
 * The merge's own decision on one pair: whether it folds the two findings into
 * one, keeps both, or reads neither.
 *
 * The oracle must read the shipped merge rather than a copy of its rule, so this
 * hands the merge a one-finding registry per side -- the smallest shape its
 * schema normalization accepts -- and counts what comes back. One finding means
 * the merge called the pair the same, two means it kept them apart, and a side the
 * merge drops even on its own (a finding the review marked inactive, or a finding
 * with no identity) leaves the pair undecidable, the third state the census
 * records and keeps out of the classes.
 *
 * @param {string} loop - `research` or `review`
 * @param {string} la - The first lineage's label
 * @param {Object} fa - The first lineage's finding
 * @param {string} lb - The second lineage's label
 * @param {Object} fb - The second lineage's finding
 * @param {boolean} dedup - Whether the merge folds near-duplicates
 * @returns {'same'|'different'|'undecidable'} The merge's decision
 */
function mergeDecision(loop, la, fa, lb, fb, dedup) {
  const field = LINEAGE_REGISTRY_FINDINGS_FIELDS[loop];
  if (typeof field !== 'string') return 'undecidable';
  const merge = loop === 'review' ? mergeReviewRegistries : mergeResearchRegistries;
  const options = { enableNearDuplicateDedup: dedup === true };
  const countOf = (registries) => {
    const merged = merge(registries, options);
    return Array.isArray(merged[field]) ? merged[field].length : 0;
  };
  // A side the merge drops on its own never reaches the comparison, so a lone
  // survivor would read as a fold that never happened.
  if (countOf([{ label: la, registry: { [field]: [fa] } }]) !== 1) return 'undecidable';
  if (countOf([{ label: lb, registry: { [field]: [fb] } }]) !== 1) return 'undecidable';
  const both = countOf([
    { label: la, registry: { [field]: [fa] } },
    { label: lb, registry: { [field]: [fb] } },
  ]);
  if (both === 1) return 'same';
  if (both === 2) return 'different';
  return 'undecidable';
}

/**
 * Score the merge against the operator's labels, under both dedup settings.
 *
 * The merge is the incumbent every run measures, so its agreement with the
 * labels is the bar the census reports; counting both settings shows whether
 * the shipped default or near-duplicate folding reads the corpus better. A
 * tie keeps the shipped default, dedup off, so folding is credited only where
 * it measurably reads more pairs right.
 *
 * @param {Array<Object>} labeled - Classed pair records, each carrying the operator's `label`
 * @returns {{method: 'dedup-on'|'dedup-off', onRight: number, offRight: number,
 *   right: number, rows: Array<{name: string, right: number, total: number,
 *     method?: 'dedup-on'|'dedup-off', rule?: string, threshold?: number}>}} Baseline scores
 */
function readBaseline(labeled) {
  let onRight = 0;
  let offRight = 0;
  let constantSameRight = 0;
  let lexicalRight = 0;
  let total = 0;
  for (const pair of Array.isArray(labeled) ? labeled : []) {
    const label = pair && pair.label;
    if (label !== 'same' && label !== 'different') continue;
    total += 1;
    const onDecision = mergeDecision(pair.loop, pair.la, pair.a, pair.lb, pair.b, true);
    const offDecision = mergeDecision(pair.loop, pair.la, pair.a, pair.lb, pair.b, false);
    if (onDecision === label) onRight += 1;
    if (offDecision === label) offRight += 1;
    if (label === 'same') constantSameRight += 1;

    const textA = typeof pair.textA === 'string' ? pair.textA : findingText(pair.a);
    const textB = typeof pair.textB === 'string' ? pair.textB : findingText(pair.b);
    const lexicalDecision = overlap(contentTokens(textA), contentTokens(textB)) >= LEXICAL_JACCARD_AT
      ? 'same'
      : 'different';
    if (lexicalDecision === label) lexicalRight += 1;
  }
  // A tie keeps the shipped default: dedup is off unless a run opts in, so the
  // baseline claims folding helps only when it measurably reads more pairs right.
  const method = onRight > offRight ? 'dedup-on' : 'dedup-off';
  const right = method === 'dedup-on' ? onRight : offRight;
  return {
    method,
    onRight,
    offRight,
    right,
    rows: [
      { name: 'merge-oracle', method, right, total },
      { name: 'constant-same', rule: 'always same', right: constantSameRight, total },
      { name: 'lexical-jaccard', threshold: LEXICAL_JACCARD_AT, right: lexicalRight, total },
    ],
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// 6. PAIR SHEET, LABELS AND GATE
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Write the pair sheet the operator labels: at most the first 60 pairs of each
 * class by SHA-256 of the pair key, each row carrying both findings' text,
 * their lineages, the run path and an empty label.
 *
 * The per-class cap keeps a hand-labeling task to one sitting, and hashing the
 * key makes the sample the same on every machine for the same corpus. A target
 * that resolves inside the repository root is refused before anything is
 * created: the sheet is the operator's gold and must stay outside the tree it
 * judges.
 *
 * @param {{'near-line': Array<Object>, 'cross-body': Array<Object>}} pairs - Classed pairs from the census
 * @param {string} sheetPath - Destination path for the sheet
 * @param {string} root - Repository root the sheet must stay outside of
 * @returns {number} Rows written
 * @throws {Error} When the target resolves inside the repository root
 */
function writePairSheet(pairs, sheetPath, root) {
  const resolved = path.resolve(sheetPath);
  const boundary = path.resolve(root);
  if (resolved === boundary || resolved.startsWith(`${boundary}${path.sep}`)) {
    throw new Error('refusing to write the pair sheet inside the repository');
  }
  const lines = [];
  for (const kind of ['near-line', 'cross-body']) {
    const classed = pairs && Array.isArray(pairs[kind]) ? pairs[kind] : [];
    const ordered = [...classed].sort((left, right) => {
      const leftHash = sha256Hex(left.key);
      const rightHash = sha256Hex(right.key);
      if (leftHash === rightHash) return 0;
      return leftHash < rightHash ? -1 : 1;
    });
    for (const pair of ordered.slice(0, SHEET_PER_CLASS)) {
      lines.push(JSON.stringify({
        pair_key: pair.key,
        class: kind,
        loop: pair.loop,
        run_dir: pair.runDir,
        lineages: [pair.la, pair.lb],
        text_a: pair.textA,
        text_b: pair.textB,
        label: '',
      }));
    }
  }
  fs.mkdirSync(path.dirname(resolved), { recursive: true });
  fs.writeFileSync(resolved, lines.length === 0 ? '' : `${lines.join('\n')}\n`, 'utf8');
  return lines.length;
}

/**
 * Parse the operator's filled pair sheet into a pair-keyed map.
 *
 * Only keys the sheet still holds are kept: a label left over from an older
 * sheet cannot score a pair the census no longer sees. Any value outside the
 * two gold classes is a typo in the gold itself, so it stops the run instead
 * of silently shrinking the labeled set.
 *
 * @param {string} text - Filled sheet contents, one JSON object per line
 * @param {Map<string, Object>} pairIndex - The sheet's pairs, keyed by pair key
 * @returns {Map<string, 'same'|'different'>} Kept labels, in file order
 * @throws {Error} When a row is not JSON, names no key, carries another value, or repeats a key
 */
function parseLabels(text, pairIndex) {
  const labels = new Map();
  const sheet = pairIndex instanceof Map ? pairIndex : new Map();
  const seen = new Set();
  const lines = text.split('\n');
  for (let index = 0; index < lines.length; index += 1) {
    const row = index + 1;
    if (lines[index].trim() === '') continue;
    let parsed;
    try {
      parsed = JSON.parse(lines[index]);
    } catch {
      throw new Error(`labels row ${row}: not JSON`);
    }
    const isPlainObject = parsed !== null && typeof parsed === 'object' && !Array.isArray(parsed);
    const key = isPlainObject ? parsed.pair_key : undefined;
    if (typeof key !== 'string' || key.length === 0) {
      throw new Error(`labels row ${row}: pair_key must be a pair key`);
    }
    const value = parsed.label;
    if (value !== 'same' && value !== 'different') {
      throw new Error(`labels row ${row}: label must be same or different, got ${JSON.stringify(value)}`);
    }
    if (seen.has(key)) throw new Error(`labels row ${row}: duplicate pair ${key}`);
    seen.add(key);
    if (!sheet.has(key)) continue;
    labels.set(key, value);
  }
  return labels;
}

/**
 * The gate's state and the one line it prints: the two label floors, the
 * baseline's headroom, or an open run with the pairs it can score.
 *
 * The gate opens only when both floors are met, so the labeled set is never
 * smaller than the comparison needs. A baseline already right on more than
 * nine pairs in ten leaves no headroom to show a gain, and the comparison is
 * strict so exactly ninety percent still opens.
 *
 * @param {Map<string, 'same'|'different'>} labels - Kept labels from the reader
 * @param {Map<string, Object>} pairIndex - The sheet's pairs, keyed by pair key
 * @param {{right: number}} baseline - The baseline the merge's own decisions set
 * @returns {{kind: 'label'|'cross-body'|'headroom'|'open', line: string}} Gate state and printed line
 */
function gateState(labels, pairIndex, baseline) {
  const sheet = pairIndex instanceof Map ? pairIndex : new Map();
  let crossBody = 0;
  for (const key of labels.keys()) {
    const pair = sheet.get(key);
    if (pair && pair.kind === 'cross-body') crossBody += 1;
  }
  const labeled = labels.size;
  if (labeled < LABEL_GATE) {
    return { kind: 'label', line: `stop: fewer than ${LABEL_GATE} labeled pairs` };
  }
  if (crossBody < CROSS_BODY_LABEL_GATE) {
    return { kind: 'cross-body', line: `stop: fewer than ${CROSS_BODY_LABEL_GATE} labeled cross-body pairs` };
  }
  if (baseline.right > HEADROOM * labeled) {
    return { kind: 'headroom', line: 'no headroom' };
  }
  return { kind: 'open', line: `open: ${labeled} labeled pairs` };
}


// ─────────────────────────────────────────────────────────────────────────────
// 7. USAGE AND MAIN
// ─────────────────────────────────────────────────────────────────────────────

const USAGE = 'usage: score-fanout-pairs.cjs [--labels <file>] [--write-pair-sheet <path>]';


/**
 * Parse the switches, run the zero-call census, resolve the label gate and,
 * when asked, write the operator's pair sheet. A refusal returns before the
 * gate line, so a run either reports every line or writes the one error it
 * refused on.
 *
 * @param {string[]} argv - Arguments after the script name
 * @param {Object} [deps] - Injected collaborators
 * @param {(line: string) => void} [deps.out] - Line writer, default stdout
 * @param {(line: string) => void} [deps.err] - Error writer, default stderr
 * @param {string} [deps.root] - Repository root the census reads, default the repo root
 * @param {Function} [deps.listTracked] - Tracked-path seam handed to the walker
 * @returns {Promise<number>} Exit code: 0 on a completed run, 2 on a refusal
 *   or unreadable input
 */
async function main(argv, deps = {}) {
  const out = deps.out ?? ((line) => process.stdout.write(`${line}\n`));
  const err = deps.err ?? ((line) => process.stderr.write(`${line}\n`));

  const root = deps.root ?? path.resolve(__dirname, '../../../../..');

  let values;
  try {
    values = parseArgs({
      args: argv,
      strict: true,
      allowPositionals: false,
      options: {
        labels: { type: 'string' },
        'write-pair-sheet': { type: 'string' },
      },
    }).values;
  } catch (error) {
    err(error instanceof Error ? error.message : String(error));
    err(USAGE);
    return 2;
  }


  const runs = walkRuns(root, { listTracked: deps.listTracked });
  const byKind = selectCandidates(root, { listTracked: deps.listTracked });

  const loops = ['research', 'review'];
  const classes = ['near-line', 'cross-body'];
  const runCounts = { research: 0, review: 0 };
  for (const run of runs) runCounts[run.loop] += 1;

  const classCounts = { 'near-line': { research: 0, review: 0 }, 'cross-body': { research: 0, review: 0 } };
  for (const kind of classes) {
    for (const pair of byKind[kind]) classCounts[kind][pair.loop] += 1;
  }
  const pairCounts = {
    research: classCounts['near-line'].research + classCounts['cross-body'].research,
    review: classCounts['near-line'].review + classCounts['cross-body'].review,
  };

  out(`runs: research=${runCounts.research} review=${runCounts.review}`);
  out(`pairs: research=${pairCounts.research} review=${pairCounts.review}`);
  out(`class near-line: research=${classCounts['near-line'].research} review=${classCounts['near-line'].review}`);
  out(`class cross-body: research=${classCounts['cross-body'].research} review=${classCounts['cross-body'].review}`);

  // The merge is the incumbent, so the census reads its own decision on every
  // classed pair under both dedup settings before a comparison opens.
  const decisions = { 'near-line': {}, 'cross-body': {} };
  let undecidable = 0;
  for (const kind of classes) {
    for (const loop of loops) {
      const bucket = { on: { same: 0, different: 0 }, off: { same: 0, different: 0 } };
      decisions[kind][loop] = bucket;
      for (const pair of byKind[kind]) {
        if (pair.loop !== loop) continue;
        const on = mergeDecision(pair.loop, pair.la, pair.a, pair.lb, pair.b, true);
        const off = mergeDecision(pair.loop, pair.la, pair.a, pair.lb, pair.b, false);
        if (on === 'undecidable' || off === 'undecidable') undecidable += 1;
        if (on === 'same') bucket.on.same += 1;
        else if (on === 'different') bucket.on.different += 1;
        if (off === 'same') bucket.off.same += 1;
        else if (off === 'different') bucket.off.different += 1;
      }
      out(`merge decisions: ${kind} ${loop} dedup-on same=${bucket.on.same} different=${bucket.on.different} dedup-off same=${bucket.off.same} different=${bucket.off.different}`);
    }
  }

  // How many findings can reach the title rule or the body gate at all: a
  // finding with no title tokens or no body text can only fall back to whole
  // record identity, and these counts keep that blind spot visible.
  const findingsByLoop = { research: [], review: [] };
  for (const run of runs) {
    for (const lineage of run.lineages) {
      for (const finding of findingsOf(root, run.loop, lineage.registry)) findingsByLoop[run.loop].push(finding);
    }
  }
  const titles = {};
  const bodies = {};
  for (const loop of loops) {
    const findings = findingsByLoop[loop];
    titles[loop] = {
      titled: findings.filter((finding) => titleTokens(finding).size > 0).length,
      total: findings.length,
    };
    bodies[loop] = {
      bodied: findings.filter((finding) => durableBodyText(finding) !== '').length,
      total: findings.length,
    };
    out(`title rule: ${loop}=${titles[loop].titled} of ${titles[loop].total} findings carry a title`);
  }
  for (const loop of loops) {
    out(`body fields: ${loop}=${bodies[loop].bodied} of ${bodies[loop].total} findings carry a body field`);
  }
  out(`merge undecidable: ${undecidable}`);

  const census = {
    runs: runCounts,
    pairs: pairCounts,
    classes: classCounts,
    decisions,
    titles,
    bodies,
    undecidable,
  };

  const pairIndex = new Map();
  for (const kind of classes) {
    for (const pair of byKind[kind]) pairIndex.set(pair.key, pair);
  }

  if (typeof values['write-pair-sheet'] === 'string') {
    try {
      writePairSheet(byKind, values['write-pair-sheet'], root);
    } catch (error) {
      err(error instanceof Error ? error.message : String(error));
      return 2;
    }
  }

  let labels = new Map();

  if (typeof values.labels === 'string' && values.labels !== '') {
    let text;
    try {
      text = fs.readFileSync(values.labels, 'utf8');
    } catch (error) {
      err(`cannot read labels: ${error instanceof Error ? error.message : String(error)}`);
      return 2;
    }

    try {
      labels = parseLabels(text, pairIndex);
    } catch (error) {
      err(error instanceof Error ? error.message : String(error));
      return 2;
    }

  }

  const labeledPairs = [];
  for (const [key, label] of labels) {
    const pair = pairIndex.get(key);
    if (pair) labeledPairs.push({ ...pair, label });
  }
  const baseline = readBaseline(labeledPairs);
  const gate = gateState(labels, pairIndex, baseline);
  out(gate.line);


  return 0;
}

// ─────────────────────────────────────────────────────────────────────────────
// 8. EXPORTS
// ─────────────────────────────────────────────────────────────────────────────

module.exports = {
  listTrackedFiles,
  walkRuns,
  findingsOf,
  findingId,
  bodyKey,
  titleTokens,
  overlap,
  findingText,
  titleOrTextOverlap,
  classifyPair,
  pairKey,
  sha256Hex,
  selectCandidates,
  mergeDecision,
  readBaseline,
  writePairSheet,
  parseLabels,
  gateState,

  main,
};

// ─────────────────────────────────────────────────────────────────────────────
// 9. CLI ENTRYPOINT
// ─────────────────────────────────────────────────────────────────────────────

if (require.main === module) {
  main(process.argv.slice(2)).then((code) => {
    process.exitCode = code;
  }).catch((error) => {
    process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
    process.exitCode = 1;
  });
}
