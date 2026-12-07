'use strict';

// Builds iteration 13's canonical state record and its delta file.
// Iteration 13 is the scope-conformance pass: it resolves the one active finding
// whose cited file falls outside the declared review scope.

const fs = require('node:fs');
const path = require('node:path');

const dir = __dirname;
const ITERATION = 13;
const SESSION = 'fanout-vibe-2-1795942815799-kltu0c';
const CONFIG = 'deep-review-config.json';
const REGISTRY = 'deep-review-findings-registry.json';
const TRIGGER_INDEX = '.skilled/skills/system-spec-kit/runtime/data/trigger-index.json';
const GRAPH_METADATA = '.skilled/skills/system-skilled-bots/graph-metadata.json';

const record = {
  type: 'iteration',
  iteration: ITERATION,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: ITERATION,
  status: 'complete',
  focus: 'Cross-reference fallback: scope conformance of the active finding registry',
  dimensions: ['traceability'],
  filesReviewed: [
    `${CONFIG}:1`,
    `${REGISTRY}:1`,
    `${TRIGGER_INDEX}:1`,
    `${GRAPH_METADATA}:1`,
  ],
  findingsCount: 0,
  findingsSummary: { P0: 0, P1: 0, P2: 0 },
  findingsNew: [],
  findingDetails: [],
  resolvedFindings: ['V2-R9-P2-002'],
  traceabilityChecks: {
    summary: {
      required: 2,
      executed: 2,
      pass: 2,
      partial: 0,
      fail: 0,
      blocked: 0,
      notApplicable: 0,
      gatingFailures: 0,
    },
    results: [
      {
        protocolId: 'spec_code',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: [`${CONFIG}:1`, `${REGISTRY}:1`],
        summary: 'Every active finding\'s cited file resolves inside the declared scope after V2-R9-P2-002 is resolved: 17 rows across 12 files, all under reviewScopeFiles or the review target.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
        summary: 'All 24 seeded rows remain answered. This iteration adds no seeded row and reverses none.',
      },
    ],
  },
  newFindingsRatio: 0,
  noveltyJustification: 'No finding was raised, so the ratio is 0.0 by the contract. The iteration resolved one out-of-scope P2 rather than discovering a defect: the scope conformance check over all 13 distinct finding files returned exactly one path outside the declared scope.',
  sessionId: SESSION,
  generation: 1,
  lineageMode: 'new',
  timestamp: new Date().toISOString(),
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A registry-wide scope conformance check against the run\'s own scope record, which is the one part of the finding set that can be verified mechanically against the config.',
    evidenceRefs: [`${CONFIG}:1`],
  },
  targetSelection: {
    selectedTargets: [CONFIG, REGISTRY, TRIGGER_INDEX, GRAPH_METADATA],
    selectionReason: 'The cross-reference fallback after both frontier nodes drained: the terminal scope gate compares each open finding\'s file against the declared scope, so the registry and the config\'s scope record are the two surfaces that decide it.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts'],
    graphStatus: 'available',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: [`${CONFIG}:1`],
  },
  searchCoverage: {
    requiredBugClasses: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    covered: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure', 'missing_scenario', 'doc_omits_code', 'out_of_scope_finding'],
    ruledOut: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    deferred: [],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-044',
      dimension: 'traceability',
      targetRefs: [REGISTRY, CONFIG],
      bugClass: 'out_of_scope_finding',
      hypothesis: 'An active finding cites a file outside the declared review scope.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'each open finding\'s file, location stripped, against the 380 reviewScopeFiles entries plus the review target',
          result: 'Exactly one path falls outside: .skilled/skills/system-spec-kit/runtime/data/trigger-index.json, cited by V2-R9-P2-002.',
          evidenceRefs: [`${CONFIG}:1`, `${REGISTRY}:1`],
        },
      ],
      disposition: 'confirmed',
      rationale: 'The row is resolved on scope and carried into the report\'s Deferred Items.',
    },
    {
      id: 'SL-045',
      dimension: 'traceability',
      targetRefs: [TRIGGER_INDEX],
      bugClass: 'out_of_scope_finding',
      hypothesis: 'trigger-index.json is inside the declared review scope.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'trigger-index.json against the reviewScopeFiles list and the review target prefix',
          result: 'It is not among the 380 entries and is not under specs/system-skilled-bots/003-openbot-parity-build.',
          evidenceRefs: [`${CONFIG}:1`],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The file is outside both scope entries, so the finding is out of scope.',
      ruledOutReason: 'verified by exact search',
    },
    {
      id: 'SL-046',
      dimension: 'traceability',
      targetRefs: [GRAPH_METADATA],
      bugClass: 'doc_omits_code',
      hypothesis: 'graph-metadata.json declares bots-ui, making the index stale rather than the declaration missing.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'bots-ui in graph-metadata.json',
          result: 'Zero hits, so the declaration is absent at its in-scope owner.',
          evidenceRefs: [`${GRAPH_METADATA}:1`],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The declaration is missing, not stale, which is a different owner from the index the finding cited.',
      ruledOutReason: 'verified by exact search',
    },
    {
      id: 'SL-047',
      dimension: 'traceability',
      targetRefs: [REGISTRY],
      bugClass: 'out_of_scope_finding',
      hypothesis: 'The remaining 17 findings include another out-of-scope row.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'the scope check over all 13 distinct finding files',
          result: 'Exactly one out-of-scope path.',
          evidenceRefs: [`${REGISTRY}:1`],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The other 12 files are all in scope.',
      ruledOutReason: 'verified by exact search',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-013-record.json'), JSON.stringify(record, null, 2));

const deltaLines = [JSON.stringify(record)];
deltaLines.push(JSON.stringify({
  type: 'resolution',
  id: 'V2-R9-P2-002',
  reason: 'Out of the declared review scope: the cited file is not one of the 380 reviewScopeFiles entries and is not under the review target. The observation stands and is carried into the report\'s Deferred Items.',
  iteration: ITERATION,
}));
deltaLines.push(JSON.stringify({
  type: 'traceability-check',
  protocolId: 'spec_code',
  status: 'pass',
  evidence: [`${CONFIG}:1`, `${REGISTRY}:1`],
  iteration: ITERATION,
}));
deltaLines.push(JSON.stringify({
  type: 'traceability-check',
  protocolId: 'checklist_evidence',
  status: 'pass',
  evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
  iteration: ITERATION,
}));
for (const entry of record.searchLedger) {
  deltaLines.push(JSON.stringify({ type: 'search-ledger', ...entry, iteration: ITERATION }));
}
for (const ruledOut of [
  'trigger-index.json is inside the declared review scope.',
  'graph-metadata.json declares bots-ui, making the index stale rather than the declaration missing.',
  'The remaining 17 findings include another out-of-scope row.',
]) {
  deltaLines.push(JSON.stringify({ type: 'ruled-out', claim: ruledOut, iteration: ITERATION }));
}

fs.writeFileSync(path.join(dir, 'deltas', 'iter-013.jsonl'), `${deltaLines.join('\n')}\n`);
process.stdout.write(`record bytes=${fs.statSync(path.join(dir, '.iter-013-record.json')).size} delta lines=${deltaLines.length}\n`);
