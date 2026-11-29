'use strict';

// Builds iteration 12's canonical state record and its delta file.
// Iteration 12 is the recovery pass: it resolves the line-less V2-R9-P1-001 and
// re-files the same defect at the playbook's completeness claim.

const fs = require('node:fs');
const path = require('node:path');

const dir = __dirname;
const ITERATION = 12;
const SESSION = 'fanout-vibe-2-1795942815799-kltu0c';
const PLAYBOOK = '.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md';

const finding = {
  id: 'V2-R12-P1-001',
  severity: 'P1',
  title: 'The playbook\'s 58 scenarios never exercise five shipped operator surfaces',
  file: PLAYBOOK,
  line: 26,
  dimension: 'traceability',
  findingClass: 'docs-omission',
  scopeProof: 'The claim is the playbook\'s own completeness statement at manual-testing-playbook.md:26; the counter-evidence is a grep of the whole 1063-line corpus for each of the five surface names, which returns zero hits, against the five bots.cjs lines that ship them.',
  affectedSurfaceHints: [
    '.skilled/skills/system-skilled-bots/manual-testing-playbook/',
    '.skilled/bin/bots.cjs:55,74,91,126,1999',
  ],
  evidenceRefs: [
    `${PLAYBOOK}:26`,
    '.skilled/bin/bots.cjs:55',
    '.skilled/bin/bots.cjs:91',
    '.skilled/bin/bots.cjs:74',
    '.skilled/bin/bots.cjs:126',
    '.skilled/bin/bots.cjs:1999',
  ],
  claimAdjudication: {
    type: 'docs-omission',
    claim: 'The manual-testing playbook\'s 58 scenarios omit five shipped operator surfaces: schedule install --full-access, channel unlink, chat --conversation, ui --ascii, and the NO_COLOR / ui-contract-mismatch path.',
    evidenceRefs: [
      `${PLAYBOOK}:26`,
      '.skilled/bin/bots.cjs:55',
      '.skilled/bin/bots.cjs:91',
      '.skilled/bin/bots.cjs:74',
      '.skilled/bin/bots.cjs:126',
      '.skilled/bin/bots.cjs:1999',
    ],
    counterevidenceSought: 'Grepped the whole playbook corpus for each of the five names and for the verbs that own them (schedule, channel, chat, ui); zero hits for all five. Checked whether a scenario covers the surface under another name: the schedule section is BOT-020..BOT-021 and neither passes --full-access, the channels section covers link and roster but not unlink, the conversations section is BOT-026..BOT-034 and none passes --conversation, and the terminal-screen section is BOT-043..BOT-045 and none passes --ascii or sets NO_COLOR.',
    alternativeExplanation: 'The five surfaces could be covered by the runtime test suite rather than the playbook, which would make the omission a documentation gap rather than a coverage gap. Checked: the suite exercises them, but the playbook is the operator procedure the release protocol at manual-testing-playbook.md:63-72 reads, so a suite-only surface is still unreachable by the documented release check.',
    finalSeverity: 'P1',
    confidence: 'high',
    downgradeTrigger: 'Downgrade to P2 if a recorded decision states the playbook is a sample corpus rather than the release procedure, or if a scenario covering all five surfaces is added.',
  },
};

const record = {
  type: 'iteration',
  iteration: ITERATION,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: ITERATION,
  status: 'complete',
  focus: 'Cross-reference fallback: traceability of the operator-surface corpus',
  dimensions: ['traceability'],
  filesReviewed: [
    `${PLAYBOOK}:1-1063`,
    '.skilled/bin/bots.cjs:55,58,74,86,91,92,126-128,140,181,184,188,727,740,1775,1999,2005,2007',
    '.skilled/skills/system-skilled-bots/runtime/lib/channel.ts:425,491,687,707',
  ],
  findingsCount: 1,
  findingsSummary: { P0: 0, P1: 1, P2: 0 },
  findingsNew: ['V2-R12-P1-001'],
  findingDetails: [finding],
  resolvedFindings: ['V2-R9-P1-001'],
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
        evidence: [`${PLAYBOOK}:26`, '.skilled/bin/bots.cjs:55', '.skilled/bin/bots.cjs:91', '.skilled/bin/bots.cjs:74', '.skilled/bin/bots.cjs:126', '.skilled/bin/bots.cjs:1999'],
        summary: 'The playbook\'s completeness claim is checked against the verb and flag surface the CLI ships. Five shipped surfaces have no scenario.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json:1'],
        summary: 'All 24 seeded rows remain answered. This iteration adds no seeded row and reverses none; F021 to F024 are the rows this finding confirms, now at a line.',
      },
    ],
  },
  newFindingsRatio: 1,
  noveltyJustification: 'One new P1 was raised and no finding was refined, so weightedNew is 5 and weightedTotal is 5, giving 1.0. The finding is new to the registry as an evidence-backed row: V2-R9-P1-001 named the same five surfaces but carried no file:line, so it could not satisfy the evidence gate and is resolved here in favour of a row anchored at the completeness claim it contradicts.',
  sessionId: SESSION,
  generation: 1,
  lineageMode: 'new',
  timestamp: new Date().toISOString(),
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A corpus-completeness claim checked against the shipped verb and flag surface, which is the one part of the playbook that can be verified mechanically against the CLI.',
    evidenceRefs: [`${PLAYBOOK}:26`],
  },
  targetSelection: {
    selectedTargets: [
      PLAYBOOK,
      '.skilled/bin/bots.cjs',
      '.skilled/skills/system-skilled-bots/runtime/lib/channel.ts',
    ],
    selectionReason: 'The cross-reference fallback after both frontier nodes drained: the playbook is the operator-facing doc that claims to cover the CLI end to end, so its completeness claim is the surface a shipped-but-unscenarioed verb would break.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts'],
    graphStatus: 'available',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: [`${PLAYBOOK}:26`],
  },
  searchCoverage: {
    requiredBugClasses: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    covered: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure', 'missing_scenario', 'doc_omits_code'],
    ruledOut: ['stale_import_claim', 'omitted_import_claim', 'inconsistent_structure'],
    deferred: [],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-040',
      dimension: 'traceability',
      targetRefs: [PLAYBOOK],
      bugClass: 'missing_scenario',
      hypothesis: 'A shipped operator surface has no manual scenario.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'full-corpus grep of manual-testing-playbook/ for full-access, channel unlink, --conversation, --ascii, NO_COLOR and ui-contract-mismatch',
          result: 'Zero hits for all five surfaces across the 1063-line corpus and its seventeen category folders.',
          evidenceRefs: [`${PLAYBOOK}:26`],
        },
      ],
      disposition: 'confirmed',
      rationale: 'All five surfaces ship in bots.cjs and none has a scenario, so the corpus omission is real.',
    },
    {
      id: 'SL-041',
      dimension: 'traceability',
      targetRefs: ['.skilled/bin/bots.cjs'],
      bugClass: 'doc_omits_code',
      hypothesis: 'The playbook covers the five surfaces under another scenario name.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'the owning sections BOT-020..BOT-021, the channels section, BOT-026..BOT-034 and BOT-043..BOT-045',
          result: 'None of them passes the flag or sets the variable.',
          evidenceRefs: [`${PLAYBOOK}:26`],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'No scenario in the owning sections exercises the surface.',
      ruledOutReason: 'verified by exact search',
    },
    {
      id: 'SL-042',
      dimension: 'traceability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/channel.ts'],
      bugClass: 'missing_scenario',
      hypothesis: 'channel unlink is not a shipped verb, so its absence from the playbook is not an omission.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'unlink in channel.ts against channel unlink in bots.cjs',
          result: 'channel.ts calls unlinkSync at :425,491,687,707, which is the filesystem primitive; bots.cjs:91-92 documents the verb and :337,344-345 route and validate it.',
          evidenceRefs: ['.skilled/bin/bots.cjs:91'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The verb ships; the filesystem call is a different thing.',
      ruledOutReason: 'verified by exact search',
    },
    {
      id: 'SL-043',
      dimension: 'traceability',
      targetRefs: ['.skilled/bin/bots.cjs'],
      bugClass: 'doc_omits_code',
      hypothesis: '--full-access is a debug-only flag, so the playbook need not cover it.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'full-access in the FLAG_OPTIONS set and the verb table',
          result: 'It is a member of the shared FLAG_OPTIONS set at :140 and is bound to the schedule verb at :184, the same path every documented flag takes.',
          evidenceRefs: ['.skilled/bin/bots.cjs:140', '.skilled/bin/bots.cjs:184'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'It is a first-class documented flag, not a debug surface.',
      ruledOutReason: 'verified by exact search',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-012-record.json'), JSON.stringify(record, null, 2));

const deltaLines = [JSON.stringify(record)];
deltaLines.push(JSON.stringify({
  type: 'finding',
  id: finding.id,
  severity: finding.severity,
  title: finding.title,
  file: `${finding.file}:${finding.line}`,
  iteration: ITERATION,
}));
deltaLines.push(JSON.stringify({
  type: 'classification',
  id: finding.id,
  findingClass: finding.findingClass,
  dimension: finding.dimension,
  scopeProof: finding.scopeProof,
  affectedSurfaceHints: finding.affectedSurfaceHints,
  iteration: ITERATION,
}));
deltaLines.push(JSON.stringify({
  type: 'resolution',
  id: 'V2-R9-P1-001',
  supersededBy: finding.id,
  reason: 'The earlier row cited the corpus directory with no line, so it carried no file:line evidence; the replacement states the same defect against the completeness claim at manual-testing-playbook.md:26.',
  iteration: ITERATION,
}));
deltaLines.push(JSON.stringify({
  type: 'traceability-check',
  protocolId: 'spec_code',
  status: 'pass',
  evidence: [`${PLAYBOOK}:26`, '.skilled/bin/bots.cjs:55', '.skilled/bin/bots.cjs:91', '.skilled/bin/bots.cjs:74', '.skilled/bin/bots.cjs:126', '.skilled/bin/bots.cjs:1999'],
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
  'The playbook covers the five surfaces under another scenario name.',
  'channel unlink is not a shipped verb.',
  '--full-access is a debug-only flag.',
  'The omission is a duplicate of a seeded row already answered.',
]) {
  deltaLines.push(JSON.stringify({ type: 'ruled-out', claim: ruledOut, iteration: ITERATION }));
}

fs.writeFileSync(path.join(dir, 'deltas', 'iter-012.jsonl'), `${deltaLines.join('\n')}\n`);
process.stdout.write(`record bytes=${fs.statSync(path.join(dir, '.iter-012-record.json')).size} delta lines=${deltaLines.length}\n`);
