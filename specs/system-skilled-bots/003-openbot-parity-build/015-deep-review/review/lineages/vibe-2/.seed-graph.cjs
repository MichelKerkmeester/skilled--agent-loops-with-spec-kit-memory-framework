'use strict';

// Builds the review coverage-graph seed batch for step_seed_coverage_graph:
// FILE nodes from review-scope-files.txt, one SLICE node for the review target,
// the four canonical DIMENSION nodes, and the COVERS edges between them.

const fs = require('node:fs');
const path = require('node:path');

const dir = __dirname;
const scopePath = path.join(dir, 'review-scope-files.txt');
const files = fs.readFileSync(scopePath, 'utf8')
  .split('\n')
  .map((line) => line.trim())
  .filter(Boolean);

const SLICE_ID = 'slice:openbot-parity-build';
const DIMENSIONS = ['correctness', 'security', 'traceability', 'maintainability'];

const nodes = [];
const edges = [];

nodes.push({
  id: SLICE_ID,
  kind: 'SLICE',
  name: 'specs/system-skilled-bots/003-openbot-parity-build',
  metadata: { reviewTarget: 'spec-folder', fileCount: files.length },
});

for (const dimension of DIMENSIONS) {
  nodes.push({
    id: `dimension:${dimension}`,
    kind: 'DIMENSION',
    name: dimension,
    metadata: { canonical: true },
  });
  edges.push({
    id: `covers:dimension:${dimension}:${SLICE_ID}`,
    relation: 'COVERS',
    sourceId: `dimension:${dimension}`,
    targetId: SLICE_ID,
  });
}

for (const file of files) {
  const fileId = `file:${file}`;
  nodes.push({ id: fileId, kind: 'FILE', name: file, metadata: { inReviewScope: true } });
  edges.push({
    id: `covers:${SLICE_ID}:${fileId}`,
    relation: 'COVERS',
    sourceId: SLICE_ID,
    targetId: fileId,
  });
}

fs.writeFileSync(path.join(dir, '.seed-nodes.json'), JSON.stringify(nodes));
fs.writeFileSync(path.join(dir, '.seed-edges.json'), JSON.stringify(edges));
process.stdout.write(`nodes=${nodes.length} edges=${edges.length}\n`);
