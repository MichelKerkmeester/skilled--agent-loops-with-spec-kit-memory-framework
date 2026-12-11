// ╔══════════════════════════════════════════════════════════════════════════╗
// ║ Lexical Ranking                                                          ║
// ╚══════════════════════════════════════════════════════════════════════════╝

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

import { readFile, realpath } from 'node:fs/promises';
import path from 'node:path';

import { compareRawStrings } from './ordering.mjs';

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

// Sized above the largest DESIGN.md in the corpus, so a full scan never clips
// a document; a document that does exceed it marks the rank degraded.
const MAX_DOCUMENT_BYTES = 256 * 1024;

export const MAX_SOURCE_SCAN_RECORDS = 1_290;
// The scan is the only ranker, so the byte cap must never stop it before the
// record cap does: a record past the cap scores 0 and silently sinks.
export const MAX_SOURCE_SCAN_BYTES = MAX_SOURCE_SCAN_RECORDS * MAX_DOCUMENT_BYTES;
const MAX_QUERY_TERMS = 12;
const MAX_QUERY_LENGTH = 1_000;

// ─────────────────────────────────────────────────────────────────────────────
// 3. SHARED SCORING
// ─────────────────────────────────────────────────────────────────────────────

function normalize(value) {
  return String(value ?? '').trim().toLowerCase();
}

function queryTerms(text) {
  if (typeof text !== 'string' || text.length > MAX_QUERY_LENGTH) {
    const error = new Error(
      `Query text must be a string of at most ${MAX_QUERY_LENGTH} characters.`,
    );
    error.code = 'invalid-query';
    throw error;
  }
  return [...new Set(text.toLowerCase().match(/[\p{L}\p{N}][\p{L}\p{N}-]*/gu) ?? [])]
    .slice(0, MAX_QUERY_TERMS)
    .map((term) => term.slice(0, 64));
}

function deterministicScore(style, request) {
  const requiredCount = style.eligibility?.matchedRequiredFacets?.length ?? 0;
  const axes = new Set((style.tokenAxes ?? []).map((entry) => normalize(entry.axis)));
  const capabilities = new Set((style.capabilities ?? []).map(normalize));
  const axisMatches = (request.axes ?? []).filter((axis) => axes.has(normalize(axis))).length;
  const needMatches = (request.needs ?? [])
    .filter((need) => capabilities.has(normalize(need))).length;
  return requiredCount * 10 + axisMatches * 2 + needMatches;
}

function applyScores(styles, lexicalScores, request) {
  return styles.map((style) => {
    const deterministic = deterministicScore(style, request);
    const lexical = Number((lexicalScores.get(style.id) ?? 0).toFixed(6));
    return {
      style,
      score: {
        deterministic,
        lexical,
        total: Number((deterministic + lexical).toFixed(6)),
      },
    };
  }).sort((left, right) => (
    right.score.total - left.score.total
    || right.score.deterministic - left.score.deterministic
    || right.score.lexical - left.score.lexical
    || compareRawStrings(left.style.id, right.style.id)
  ));
}

function isContained(rootPath, candidatePath) {
  const relative = path.relative(rootPath, candidatePath);
  return relative === '' || (!relative.startsWith('..') && !path.isAbsolute(relative));
}

async function readDesignDocument(corpusRoot, corpusRealPath, style, maxDocumentBytes) {
  const designPath = path.join(corpusRoot, style.slug, 'DESIGN.md');
  try {
    const designRealPath = await realpath(designPath);
    if (!isContained(corpusRealPath, designRealPath)) {
      const error = new Error(`DESIGN.md escapes the corpus root for ${style.id}.`);
      error.code = 'path-escape';
      throw error;
    }
    const buffer = await readFile(designRealPath);
    return {
      document: buffer.subarray(0, maxDocumentBytes),
      clipped: buffer.byteLength > maxDocumentBytes,
    };
  } catch (error) {
    if (error.code === 'ENOENT') return { document: Buffer.alloc(0), clipped: false };
    throw error;
  }
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. BOUNDED SOURCE SCAN
// ─────────────────────────────────────────────────────────────────────────────

function countTerm(text, term) {
  let count = 0;
  let offset = 0;
  while (count < 20) {
    const index = text.indexOf(term, offset);
    if (index === -1) break;
    count += 1;
    offset = index + term.length;
  }
  return count;
}

/**
 * Rank eligible styles using a bounded live scan of DESIGN.md sources.
 *
 * @param {Object[]} styles - Already eligible manifest records.
 * @param {Object} request - Generic retrieval request.
 * @param {string} corpusRoot - Styles corpus root.
 * @param {Object} [limits] - Scan limits: maxRecords, maxBytes and maxDocumentBytes.
 * @returns {Promise<{scores:Map,scannedRecords:number,scannedBytes:number,truncated:boolean}>} Scan result.
 */
export async function rankWithSourceScan(styles, request, corpusRoot, limits = {}) {
  const maxRecords = limits.maxRecords ?? MAX_SOURCE_SCAN_RECORDS;
  const maxBytes = limits.maxBytes ?? MAX_SOURCE_SCAN_BYTES;
  const maxDocumentBytes = limits.maxDocumentBytes ?? MAX_DOCUMENT_BYTES;
  const terms = queryTerms(request.text ?? '');
  const scores = new Map();
  const corpusRealPath = await realpath(corpusRoot);
  let scannedRecords = 0;
  let scannedBytes = 0;
  let truncated = false;
  const orderedStyles = styles.slice().sort(
    (left, right) => compareRawStrings(left.id, right.id),
  );
  for (const style of orderedStyles) {
    if (scannedRecords >= maxRecords || scannedBytes >= maxBytes) break;
    const remainingBytes = maxBytes - scannedBytes;
    const { document, clipped } = await readDesignDocument(
      corpusRoot,
      corpusRealPath,
      style,
      maxDocumentBytes,
    );
    const body = document.subarray(0, remainingBytes);
    if (clipped || body.byteLength < document.byteLength) truncated = true;
    scannedRecords += 1;
    scannedBytes += body.byteLength;
    const title = normalize(style.title);
    const thesis = normalize(style.thesis);
    const source = body.toString('utf8').toLowerCase();
    let score = 0;
    for (const term of terms) {
      score += countTerm(title, term) * 5;
      score += countTerm(thesis, term) * 3;
      score += countTerm(source, term);
    }
    scores.set(style.id, score);
  }
  return { scores, scannedRecords, scannedBytes, truncated };
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. PUBLIC RANKING API
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Order an already eligible set with a bounded live scan of DESIGN.md sources.
 *
 * @param {Object[]} eligibleStyles - Records that passed deterministic gates.
 * @param {Object} request - Generic retrieval request.
 * @param {Object} options - Ranking paths and scan controls.
 * @param {string} options.corpusRoot - Styles corpus root.
 * @param {Object} [options.scanLimits] - Record, corpus byte and per-document byte limits for the scan.
 * @returns {Promise<Object>} Ranked eligible records and scan metadata.
 */
export async function rankEligibleStyles(eligibleStyles, request, options) {
  if (!Array.isArray(eligibleStyles)) {
    const error = new TypeError('eligibleStyles must be an array.');
    error.code = 'invalid-input';
    throw error;
  }
  const scan = await rankWithSourceScan(
    eligibleStyles,
    request,
    options.corpusRoot,
    options.scanLimits,
  );
  return {
    ranked: applyScores(eligibleStyles, scan.scores, request),
    // A limit that stops the scan early or cuts a document short leaves the
    // ordering partial, so the caller must be able to tell.
    degraded: scan.truncated || scan.scannedRecords < eligibleStyles.length,
    rankingMode: 'source-scan',
    scannedRecords: scan.scannedRecords,
    scannedBytes: scan.scannedBytes,
  };
}
