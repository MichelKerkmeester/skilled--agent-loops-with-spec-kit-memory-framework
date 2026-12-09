// ───────────────────────────────────────────────────────────────────
// MODULE: Finding Identity
// ───────────────────────────────────────────────────────────────────
// Lineages mint their own finding ids, so one defect reported by four
// reviewers arrives as four rows with four ids and four wordings of one
// title. Counting those rows reads a repeated finding as four, and a
// review-until-clean loop that compares counts between rounds then sees no
// progress where there was some. This module groups rows that name the same
// file with largely the same title words and gives each group one stable key,
// so callers can count distinct findings beside the raw rows.

'use strict';

const crypto = require('node:crypto');

// Filler words removed before titles are compared, so the overlap keys on the
// words that tell one finding from another.
const TITLE_STOPWORDS = new Set([
  'a', 'an', 'the', 'in', 'on', 'at', 'to', 'of', 'for', 'and', 'or', 'with', 'without',
  'is', 'are', 'was', 'were', 'be', 'no', 'not', 'so', 'that', 'this', 'it', 'its', 'as',
  'by', 'from', 'into', 'after', 'before', 'when', 'where', 'which', 'has', 'have',
  'still', 'while', 'than', 'but',
]);

// Two titles on one file that share at least half their content words name one
// defect. Rewordings of one finding measured 0.83 to 0.91 on the audited run,
// and distinct findings on the same file shared one word or none.
const IDENTITY_TITLE_OVERLAP = 0.5;

const SEVERITY_ORDER = ['P0', 'P1', 'P2'];

/**
 * Normalize a finding's file reference so the same path written with a leading
 * "./", backslashes or a trailing ":line" compares equal.
 *
 * @param {unknown} value - The finding's file, filePath or location field.
 * @returns {string} The normalized path, or '' when none is given.
 */
function normalizeFindingPath(value) {
  if (typeof value !== 'string') return '';
  return value
    .trim()
    .replace(/\\/g, '/')
    .replace(/^\.\//, '')
    .replace(/:\d+(?:-\d+)?$/, '');
}

/**
 * Read the path a finding points at, whichever field its producer used.
 *
 * @param {Record<string, unknown>} finding - One finding record.
 * @returns {string} The normalized path, or ''.
 */
function findingPath(finding) {
  return normalizeFindingPath(finding.file ?? finding.filePath ?? finding.location ?? '');
}

/**
 * Split a finding title into its content words.
 *
 * @param {unknown} title - The finding title.
 * @returns {Set<string>} Lowercase content tokens.
 */
function titleTokens(title) {
  const raw = typeof title === 'string' ? title.toLowerCase() : '';
  return new Set(raw.split(/[^a-z0-9]+/).filter((token) => token && !TITLE_STOPWORDS.has(token)));
}

/**
 * Jaccard overlap of two token sets. Two empty sets share nothing to compare,
 * so they do not count as the same finding.
 *
 * @param {Set<string>} left - First token set.
 * @param {Set<string>} right - Second token set.
 * @returns {number} Overlap from 0 to 1.
 */
function tokenOverlap(left, right) {
  if (left.size === 0 || right.size === 0) return 0;
  let shared = 0;
  for (const token of left) if (right.has(token)) shared += 1;
  return shared / (left.size + right.size - shared);
}

function severityRank(severity) {
  const index = SEVERITY_ORDER.indexOf(severity);
  return index < 0 ? SEVERITY_ORDER.length : index;
}

/**
 * Group findings into identities: two findings share one when they name the
 * same file and their titles overlap at or above the threshold, and the
 * grouping is transitive. Each group's key hashes its file and the sorted
 * title words of its first member in title order, so the key does not depend
 * on the order the rows arrived in.
 *
 * @param {Array<Record<string, unknown>>} findings - Finding records.
 * @param {{ threshold?: number }} [options] - Overlap threshold override.
 * @returns {Array<{ identityKey: string, file: string, severity: string, findingIds: string[], members: number[] }>} One entry per identity, in key order.
 */
function groupFindingIdentities(findings, options = {}) {
  const threshold = typeof options.threshold === 'number' ? options.threshold : IDENTITY_TITLE_OVERLAP;
  const rows = findings.map((finding, index) => ({
    index,
    file: findingPath(finding),
    tokens: titleTokens(finding.title),
    title: typeof finding.title === 'string' ? finding.title.trim().toLowerCase() : '',
    id: String(finding.findingId ?? finding.id ?? ''),
    severity: String(finding.severity ?? ''),
  }));

  const parent = rows.map((row) => row.index);
  const find = (index) => {
    let root = index;
    while (parent[root] !== root) root = parent[root];
    while (parent[index] !== root) {
      const next = parent[index];
      parent[index] = root;
      index = next;
    }
    return root;
  };

  for (let i = 0; i < rows.length; i += 1) {
    for (let j = i + 1; j < rows.length; j += 1) {
      if (rows[i].file !== rows[j].file) continue;
      if (tokenOverlap(rows[i].tokens, rows[j].tokens) < threshold) continue;
      parent[find(j)] = find(i);
    }
  }

  const groups = new Map();
  for (const row of rows) {
    const root = find(row.index);
    if (!groups.has(root)) groups.set(root, []);
    groups.get(root).push(row);
  }

  const identities = [...groups.values()].map((members) => {
    const ordered = [...members].sort((a, b) => (a.title < b.title ? -1 : a.title > b.title ? 1 : a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
    const canonical = ordered[0];
    const keySource = canonical.file + '\u0001' + [...canonical.tokens].sort().join(' ');
    const severity = [...members].sort((a, b) => severityRank(a.severity) - severityRank(b.severity))[0].severity;
    return {
      identityKey: 'fid-' + crypto.createHash('sha256').update(keySource).digest('hex').slice(0, 12),
      file: canonical.file,
      severity,
      findingIds: ordered.map((row) => row.id).filter(Boolean),
      members: members.map((row) => row.index).sort((a, b) => a - b),
    };
  });

  return identities.sort((a, b) => (a.identityKey < b.identityKey ? -1 : a.identityKey > b.identityKey ? 1 : 0));
}

/**
 * Count distinct identities per severity. An identity takes the highest
 * severity any of its rows carries, matching the merge's strongest-restriction
 * rule, so a repeated P1 that one reviewer rated P0 counts once, as P0.
 *
 * @param {Array<Record<string, unknown>>} findings - Active finding records.
 * @param {{ threshold?: number }} [options] - Overlap threshold override.
 * @returns {{ P0: number, P1: number, P2: number, identities: ReturnType<typeof groupFindingIdentities> }} Distinct counts and the identities behind them.
 */
function countDistinctFindings(findings, options = {}) {
  const identities = groupFindingIdentities(findings, options);
  const counts = { P0: 0, P1: 0, P2: 0 };
  for (const identity of identities) {
    if (Object.prototype.hasOwnProperty.call(counts, identity.severity)) counts[identity.severity] += 1;
  }
  return { ...counts, identities };
}

module.exports = {
  IDENTITY_TITLE_OVERLAP,
  normalizeFindingPath,
  titleTokens,
  tokenOverlap,
  groupFindingIdentities,
  countDistinctFindings,
};
