// Iteration 8 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R8-P1-001',
    severity: 'P1',
    cls: 'traceability',
    title: 'The install refusal names checker-failed where the contract names the invariant',
    file: '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595',
    seeded: ['F001', 'F002'],
  },
];

const rec = {
  type: 'iteration',
  iteration: 8,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 8,
  status: 'complete',
  focus: 'Cross-reference fallback: the remaining seeded rows',
  dimensions: ['traceability'],
  filesReviewed: [
    '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:575-600',
    '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:290-310',
    '.skilled/bin/bots.cjs:1762-1800',
    'specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:85-95',
    'specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md:30-55',
  ],
  findingsCount: 1,
  findingsSummary: { P0: 0, P1: 1, P2: 0 },
  findingsNew: findings.map((f) => f.id),
  findingDetails: findings.map((f) => ({
    id: f.id,
    severity: f.severity,
    title: f.title,
    file: f.file,
    findingClass: f.cls,
    scopeProof: 'both sides inside reviewScopeFiles',
    affectedSurfaceHints: [
      '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts',
      '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs',
      'specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md',
    ],
    seededFindingIds: f.seeded,
  })),
  traceabilityChecks: {
    summary: { required: 2, executed: 2, pass: 0, partial: 1, fail: 1, blocked: 0, notApplicable: 0, gatingFailures: 1 },
    results: [
      {
        protocolId: 'spec_code',
        status: 'fail',
        gateClass: 'hard',
        applicable: true,
        evidence: [
          'specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91',
          'specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md:52',
          '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595',
        ],
        summary: 'The contract names routine-floor-15-minutes as the install refusal reason and the installer returns checker-failed.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary:
          'Thirteen of the 24 seeded rows reached (F001, F002, F003, F004, F005, F006, F007, F008, F009, F010, F011, F013, F014). F001 and F002 are the same defect and are filed once. 11 rows not yet reached.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'The one finding is new to this lineage and refines nothing earlier, so the weighted new total equals the weighted total: 1x5 / 5 = 1.0. It confirms two seeded rows that describe one defect, so it is filed once rather than twice.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A refusal table two phases both write, against the one installer path that produces the line.',
    evidenceRefs: [
      'specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:91',
      '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595',
    ],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/skills/system-skilled-bots/runtime/lib/installer.ts',
      '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs',
      '.skilled/bin/bots.cjs',
      'specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md',
      'specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md',
    ],
    selectionReason:
      'The cross-reference fallback: seeded rows F001 and F002 name the install refusal, and the contract and the installer are the two surfaces that decide it.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/scheduler.ts'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595'],
  },
  searchCoverage: {
    requiredBugClasses: ['refusal_reason_mismatch', 'checker_id_lost', 'second_install_path'],
    covered: ['refusal_reason_mismatch', 'checker_id_lost', 'second_install_path'],
    ruledOut: ['checker_id_lost', 'second_install_path'],
    deferred: ['F015', 'F016', 'F017', 'F018', 'F019', 'F020', 'F021', 'F022', 'F023', 'F024'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-029',
      dimension: 'traceability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/installer.ts'],
      bugClass: 'refusal_reason_mismatch',
      hypothesis: 'The install refusal reason differs from the one the contract names.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: 'installer.ts:592-596 against 002-routine-layer/design/refusals.md:52 and contracts/refusals.md:91',
          result: 'The installer returns checker-failed for every checker failure; the contract fixes bots: routine-floor-15-minutes: <detail> with exit 4.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595', 'specs/system-skilled-bots/003-openbot-parity-build/002-routine-layer/design/refusals.md:52'],
        },
      ],
      disposition: 'finding',
      rationale: 'The contract names the invariant id as the refusal reason and the installer discards it.',
      linkedFindingId: 'V2-R8-P1-001',
    },
    {
      id: 'SL-030',
      dimension: 'traceability',
      targetRefs: ['.skilled/skills/system-skilled-bots/scripts/bot-check.cjs'],
      bugClass: 'checker_id_lost',
      hypothesis: 'The checker reports the floor failure under a generic id.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:290-310',
          result: 'The checker passes floor.reason, which is routine-floor-15-minutes.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:300-301'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The checker side of the contract is correct.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-031',
      dimension: 'traceability',
      targetRefs: ['.skilled/bin/bots.cjs'],
      bugClass: 'second_install_path',
      hypothesis: 'A second install path returns the invariant id directly, or installerRefusal rewrites the reason.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'installSchedule and installerRefusal in .skilled/bin/bots.cjs',
          result: 'Both the install and schedule install verbs reach the one checker call, and installerRefusal prints the reason it is given.',
          evidenceRefs: ['.skilled/bin/bots.cjs:1780'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'There is one install path and no rewrite.',
      ruledOutReason: 'verified by exact search',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-008-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 8,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One contract departure; no P0. The checker produces the right invariant id and the installer discards it for a generic reason.',
    iteration: 8,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The checker reports the floor failure under a generic id',
    reason: 'bot-check.cjs:300-301 passes floor.reason, which is routine-floor-15-minutes',
    iteration: 8,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A second install path returns the invariant id directly, or installerRefusal rewrites the reason',
    reason: 'both install verbs reach the one checker call at installer.ts:592 and installerRefusal prints the reason it is given',
    iteration: 8,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-008.jsonl'), delta.join('\n') + '\n');
console.log('iter-008 record + delta written; delta lines', delta.length);
