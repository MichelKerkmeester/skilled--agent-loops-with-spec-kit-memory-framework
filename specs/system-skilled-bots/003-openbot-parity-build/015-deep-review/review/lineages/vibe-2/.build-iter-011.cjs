// Iteration 11 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const rec = {
  type: 'iteration',
  iteration: 11,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 11,
  status: 'complete',
  focus: 'Frontier node F-1-002: maintainability',
  frontierNodeId: 'F-1-002',
  dimensions: ['maintainability'],
  filesReviewed: [
    '.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120',
    '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/posture.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/channel.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts',
    '.skilled/skills/system-skilled-bots/runtime/lib/channel-queue.ts',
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
          '.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120',
          '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:25-40',
        ],
        summary: 'Every Imports claim names a sibling the module imports, and every sibling a module imports is named in its row. Both directions are clean.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
        summary: 'All 24 seeded rows remain answered; this iteration adds no row and reverses none.',
      },
    ],
  },
  newFindingsRatio: 0.0,
  noveltyJustification:
    'No finding was raised, so the ratio is 0.0 by the contract. The node maintainability dimension is clean on the two checks that would surface a defect: the import claims in both directions and the section convention across the six seams.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A per-module inventory whose Imports clause is the one part of a row that can be checked mechanically against the module.',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/skills/system-skilled-bots/runtime/lib/README.md',
      '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/posture.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts',
    ],
    selectionReason:
      'The F-1-002 maintainability dimension: the README inventory and the six seams it describes are the surfaces a follow-on change has to fit.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120'],
  },
  searchCoverage: {
    requiredBugClasses: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    covered: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    ruledOut: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    deferred: [],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-037',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md'],
      bugClass: 'stale_import_claim',
      hypothesis: 'A README row names an import the module lacks.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'each Imports claim in README.md:45-120, grepped against the named module for from ./<name>.js',
          result: 'Every claim resolves.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every claimed import exists in the module.',
      ruledOutReason: 'verified by mechanical extraction',
    },
    {
      id: 'SL-038',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib'],
      bugClass: 'omitted_import_claim',
      hypothesis: 'A module imports a sibling its row omits.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'each module sibling import, checked against its row claim',
          result: 'No module imports a sibling its row omits.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:45-120'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The reverse direction is clean too.',
      ruledOutReason: 'verified by mechanical extraction',
    },
    {
      id: 'SL-039',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib'],
      bugClass: 'inconsistent_structure',
      hypothesis: 'The six seams follow different structural conventions.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'numbered section headers across runner, dispatch, apps, posture, isolation and delivery',
          result: 'All six use the numbered convention, with 6, 5, 3, 3, 7 and 5 sections.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:138-141'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The six seams share one structure.',
      ruledOutReason: 'verified by exact search',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-011-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'No finding. The F-1-002 maintainability dimension is clean on the import claims in both directions and on the section convention across the six seams.',
    iteration: 11,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A README row names an import the module lacks, or a module imports a sibling its row omits',
    reason: 'both directions checked mechanically across eleven modules and every claim resolves',
    iteration: 11,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The six seams follow different structural conventions',
    reason: 'all six use the numbered section headers, with 3 to 7 sections each',
    iteration: 11,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-011.jsonl'), delta.join('\n') + '\n');
console.log('iter-011 record + delta written; delta lines', delta.length);
