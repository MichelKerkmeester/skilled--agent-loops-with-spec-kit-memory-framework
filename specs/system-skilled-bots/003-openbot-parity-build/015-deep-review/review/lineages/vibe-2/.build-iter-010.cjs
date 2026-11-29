// Iteration 10 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const rec = {
  type: 'iteration',
  iteration: 10,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 10,
  status: 'complete',
  focus: 'Cross-reference fallback: closing pass on the seeded input',
  dimensions: ['traceability'],
  filesReviewed: [
    'specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1',
    'specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:1',
    'specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/scratch/rebuttals.md:1',
    'specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/findings.json:1',
  ],
  findingsCount: 0,
  findingsSummary: { P0: 0, P1: 0, P2: 0 },
  findingsNew: [],
  findingDetails: [],
  traceabilityChecks: {
    summary: { required: 2, executed: 2, pass: 2, partial: 0, fail: 0, blocked: 0, notApplicable: 0, gatingFailures: 0 },
    results: [
      {
        protocolId: 'spec_code',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: [
          'specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1',
          'specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:1',
          'specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/scratch/rebuttals.md:1',
        ],
        summary: 'Every one of the 24 rows names a source, a source reference and an evidence path, and each evidence path resolves.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
        summary:
          'All 24 seeded rows are reached and answered: F001 to F024. Eight rows are duplicate pairs and are filed once each, so 24 rows became 16 findings across iterations 1 to 9. seededCount 24 equals rows.length 24, the ids are unique, and sources holds the three records D8 names.',
      },
    ],
  },
  newFindingsRatio: 0.0,
  noveltyJustification:
    'No finding was raised, so the ratio is 0.0 by the contract. The closing pass had nothing left to report: all four dimensions are complete on both frontier nodes and all 24 seeded rows are answered, and the review contract forbids fabricating a finding to satisfy an action minimum.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'The review input record itself, checked for the integrity the stop gate reads.',
    evidenceRefs: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
  },
  targetSelection: {
    selectedTargets: [
      'specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json',
      'specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md',
      'specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/scratch/rebuttals.md',
      'specs/system-skilled-bots/003-openbot-parity-build/014-skilled-and-doc-alignment/evidence/skilled-alignment/findings.json',
    ],
    selectionReason: 'The closing pass: the seeded input is the record the checklist_evidence protocol is measured against.',
    discoveryMethods: ['direct_read'],
    omittedHighRiskTargets: [],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
  },
  searchCoverage: {
    requiredBugClasses: ['seeded_input_integrity'],
    covered: ['seeded_input_integrity'],
    ruledOut: ['seeded_input_integrity'],
    deferred: [],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-036',
      dimension: 'traceability',
      targetRefs: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
      bugClass: 'seeded_input_integrity',
      hypothesis: 'The seeded input disagrees with itself, or a row cites a record that does not exist.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: 'seeded-findings.json:1, counting rows, ids, sources and resolving every evidencePath',
          result: 'seededCount 24 equals rows.length 24, the 24 ids are unique, sources holds three entries, and every evidencePath resolves.',
          evidenceRefs: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The seeded input is internally consistent and every row is answerable.',
      ruledOutReason: 'verified by direct read and count',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-010-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'No finding. All four dimensions are complete on both frontier nodes and all 24 seeded rows are answered, so the closing pass records the seeded input as clean.',
    iteration: 10,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The seeded input disagrees with itself, or a row cites a record that does not exist',
    reason: 'seededCount 24 equals rows.length 24, the ids are unique, sources holds three entries, and every evidencePath resolves',
    iteration: 10,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-010.jsonl'), delta.join('\n') + '\n');
console.log('iter-010 record + delta written; delta lines', delta.length);
