// ╔══════════════════════════════════════════════════════════════════════════╗
// ║ Lexical Ranking Fixtures                                                ║
// ╚══════════════════════════════════════════════════════════════════════════╝

import assert from 'node:assert/strict';
import test from 'node:test';

import { applyEligibility } from '../../lib/engine/eligibility.mjs';
import { buildManifest } from '../../lib/engine/manifest.mjs';
import { rankEligibleStyles } from '../../lib/engine/rank-lexical.mjs';
import { STYLE_ALPHA, createFixtureCorpus } from './fixtures.mjs';

test('a full source scan ranks the best text match first and is not degraded', async (context) => {
  const fixture = await createFixtureCorpus();
  context.after(fixture.cleanup);
  const manifest = await buildManifest(fixture.root);
  const request = { text: 'warm cream editorial' };
  const { eligible } = applyEligibility(manifest.styles, request);

  const result = await rankEligibleStyles(eligible, request, { corpusRoot: fixture.root });
  assert.equal(result.rankingMode, 'source-scan');
  assert.equal(result.degraded, false);
  assert.equal(result.scannedRecords, eligible.length);
  assert.equal(result.ranked[0].style.id, STYLE_ALPHA.id);
});

test('a scan stopped by its record limit reports a degraded rank', async (context) => {
  const fixture = await createFixtureCorpus();
  context.after(fixture.cleanup);
  const manifest = await buildManifest(fixture.root);
  const request = { text: 'warm cream editorial' };
  const { eligible } = applyEligibility(manifest.styles, request);
  assert.ok(eligible.length > 1);

  const result = await rankEligibleStyles(eligible, request, {
    corpusRoot: fixture.root,
    scanLimits: { maxRecords: 1 },
  });
  assert.equal(result.rankingMode, 'source-scan');
  assert.equal(result.degraded, true);
  assert.equal(result.scannedRecords, 1);
});

test('a scan stopped by its byte limit reports a degraded rank', async (context) => {
  const fixture = await createFixtureCorpus();
  context.after(fixture.cleanup);
  const manifest = await buildManifest(fixture.root);
  const request = { text: 'warm cream editorial' };
  const { eligible } = applyEligibility(manifest.styles, request);

  const result = await rankEligibleStyles(eligible, request, {
    corpusRoot: fixture.root,
    scanLimits: { maxBytes: 10 },
  });
  assert.equal(result.degraded, true);
  assert.equal(result.scannedBytes, 10);
});

test('a document clipped by its per-document limit reports a degraded rank', async (context) => {
  const fixture = await createFixtureCorpus();
  context.after(fixture.cleanup);
  const manifest = await buildManifest(fixture.root);
  const request = { text: 'warm cream editorial' };
  const { eligible } = applyEligibility(manifest.styles, request);

  const result = await rankEligibleStyles(eligible, request, {
    corpusRoot: fixture.root,
    scanLimits: { maxDocumentBytes: 10 },
  });
  assert.equal(result.scannedRecords, eligible.length);
  assert.equal(result.degraded, true);
});
