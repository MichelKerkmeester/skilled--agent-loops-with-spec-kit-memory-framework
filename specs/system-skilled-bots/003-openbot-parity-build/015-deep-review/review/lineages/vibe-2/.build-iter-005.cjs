// Iteration 5 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R5-P1-001',
    severity: 'P1',
    cls: 'traceability',
    title: 'The design state index still documents the Chat tab as a phase 010 placeholder',
    file: '.skilled/crates/bots-tui/design/mockups.md:50',
    seeded: ['F006'],
  },
  {
    id: 'V2-R5-P2-001',
    severity: 'P2',
    cls: 'traceability',
    title: 'A state-root-relative path in the runtime README is read as a repository path',
    file: '.skilled/skills/system-skilled-bots/runtime/lib/README.md:84',
    seeded: ['F011'],
  },
];

const rec = {
  type: 'iteration',
  iteration: 5,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 5,
  status: 'complete',
  focus: 'Frontier node F-1-002: traceability',
  frontierNodeId: 'F-1-002',
  dimensions: ['traceability'],
  filesReviewed: [
    '.skilled/crates/bots-tui/design/mockups.md:40-60,305-390',
    '.skilled/crates/bots-tui/design/chat-mockups.md:1-40',
    '.skilled/crates/bots-tui/tests/panes/chat.rs:1-60',
    '.skilled/crates/bots-tui/src/view/panes.rs:1070-1250',
    '.skilled/crates/bots-tui/README.md:41-71,203-247',
    '.skilled/skills/system-skilled-bots/runtime/lib/README.md:15,45-84',
    '.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:162-200,277-303,1160-1180',
    '.github/workflows/bots-runtime.yml:176-195',
  ],
  findingsCount: 2,
  findingsSummary: { P0: 0, P1: 1, P2: 1 },
  findingsNew: findings.map((f) => f.id),
  findingDetails: findings.map((f) => ({
    id: f.id,
    severity: f.severity,
    title: f.title,
    file: f.file,
    findingClass: f.cls,
    scopeProof: 'both sides inside reviewScopeFiles',
    affectedSurfaceHints:
      f.seeded[0] === 'F006'
        ? [
            '.skilled/crates/bots-tui/design/mockups.md',
            'specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md',
            '.skilled/crates/bots-tui/README.md',
          ]
        : ['.skilled/skills/system-skilled-bots/runtime/lib/README.md', '.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py'],
    seededFindingIds: f.seeded,
  })),
  traceabilityChecks: {
    summary: { required: 2, executed: 2, pass: 1, partial: 1, fail: 0, blocked: 0, notApplicable: 0, gatingFailures: 0 },
    results: [
      {
        protocolId: 'spec_code',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: [
          '.skilled/crates/bots-tui/design/chat-mockups.md:1-40',
          '.skilled/crates/bots-tui/src/view/panes.rs:1070-1250',
          '.skilled/crates/bots-tui/tests/panes/chat.rs:32',
        ],
        summary: "The Chat tab's thirteen states are the ones the pane draws, and the test asserts the superseded placeholder is absent.",
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary:
          'Ten of the 24 seeded rows reached (F003, F004, F005, F006, F007, F008, F009, F010, F011, F013); F003 and F004 are duplicates of F007 and F008. 14 rows not yet reached.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'Both findings are new to this lineage and neither refines an earlier one, so the weighted new total equals the weighted total: (1x5 + 1x1) / 6 = 1.0. One confirms seeded row F006 at its seeded severity; the other confirms F011 in substance and downgrades it to P2 on the evidence that no gate runs the checker.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A design document two phases both write, pinned to its packet source by a CI diff, against the code and the test that superseded it.',
    evidenceRefs: ['.skilled/crates/bots-tui/design/mockups.md:50', '.github/workflows/bots-runtime.yml:186'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/crates/bots-tui/design/mockups.md',
      '.skilled/crates/bots-tui/design/chat-mockups.md',
      '.skilled/crates/bots-tui/tests/panes/chat.rs',
      '.skilled/crates/bots-tui/src/view/panes.rs',
      '.skilled/crates/bots-tui/README.md',
      '.skilled/skills/system-skilled-bots/runtime/lib/README.md',
      '.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py',
      '.github/workflows/bots-runtime.yml',
    ],
    selectionReason:
      'The F-1-002 traceability dimension: the design copies are the records two phases both write, and the runtime README is the doc the seeded rows F003, F004 and F011 name.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/crates/bots-tui/design/README.md'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/crates/bots-tui/design/mockups.md:50', '.skilled/skills/system-skilled-bots/runtime/lib/README.md:84'],
  },
  searchCoverage: {
    requiredBugClasses: ['stale_design_record', 'unresolved_doc_reference', 'cross_phase_copy_drift', 'stale_test_shape'],
    covered: ['stale_design_record', 'unresolved_doc_reference', 'cross_phase_copy_drift', 'stale_test_shape'],
    ruledOut: ['cross_phase_copy_drift', 'stale_test_shape'],
    deferred: ['F001', 'F002', 'F014', 'F015', 'F016', 'F017', 'F018', 'F019', 'F020', 'F021', 'F022', 'F023', 'F024'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-018',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/design/mockups.md', '.skilled/crates/bots-tui/src/view/panes.rs'],
      bugClass: 'stale_design_record',
      hypothesis: 'A design document presents a state the code no longer draws as current.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/design/mockups.md:40-60,305-390 against src/view/panes.rs:1070-1250 and tests/panes/chat.rs:32',
          result: 'The index lists state 4 as a phase 010 placeholder and the frame draws it twice, while the pane draws the real chat and the test asserts the placeholder text is absent.',
          evidenceRefs: ['.skilled/crates/bots-tui/design/mockups.md:50', '.skilled/crates/bots-tui/tests/panes/chat.rs:32'],
        },
      ],
      disposition: 'finding',
      rationale: 'The doc, the code and the test disagree, and the CI diff pins the doc to a packet source that must change first.',
      linkedFindingId: 'V2-R5-P1-001',
    },
    {
      id: 'SL-019',
      dimension: 'traceability',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md'],
      bugClass: 'unresolved_doc_reference',
      hypothesis: 'A state-root-relative path in the README is read as a repository path by the reference checker.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'every backticked token with a slash in runtime/lib/README.md, resolved from the README folder and each folder above it',
          result: 'Three tokens resolve nowhere: .local/state, channels/queue/ and secrets/index.lock. Only channels/queue/ passes looks_like_path.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:84', '.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:277-303'],
        },
        {
          method: 'exact_search',
          queryOrPath: 'check_readme_references in .github and in validate.sh',
          result: 'No caller, so the unresolved reference fails no gate.',
          evidenceRefs: ['.github/workflows/bots-runtime.yml:176-195'],
        },
      ],
      disposition: 'finding',
      rationale: 'The reference is unresolved to the checker but the checker is not a gate, so the seeded P1 is downgraded to P2.',
      linkedFindingId: 'V2-R5-P2-001',
    },
    {
      id: 'SL-020',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/design/mockups.md', '.skilled/crates/bots-tui/design/chat-mockups.md'],
      bugClass: 'cross_phase_copy_drift',
      hypothesis: 'A design copy has drifted from its packet source.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: 'diff of both design copies against their phase 003 and phase 010 sources',
          result: 'Both diffs are empty.',
          evidenceRefs: ['.github/workflows/bots-runtime.yml:186-187'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The copies are faithful; the defect is in the source the diff propagates.',
      ruledOutReason: 'verified by diff',
    },
    {
      id: 'SL-021',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/tests/panes/chat.rs'],
      bugClass: 'stale_test_shape',
      hypothesis: 'A test asserts the superseded Chat placeholder.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/tests/panes/chat.rs:1-60',
          result: 'The test asserts the drawn body does not contain phase 010, which is the current shape.',
          evidenceRefs: ['.skilled/crates/bots-tui/tests/panes/chat.rs:32'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The test encodes the current shape; the design doc is the stale side.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-005-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 5,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One stale design record and one unresolved doc reference; no P0. The design copies are faithful to their sources, so the P1 is a defect in the phase 003 source the CI diff pins.',
    iteration: 5,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A design copy has drifted from its packet source',
    reason: 'both diffs at .github/workflows/bots-runtime.yml:186-187 are empty',
    iteration: 5,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A test asserts the superseded Chat placeholder',
    reason: 'tests/panes/chat.rs:32 asserts the drawn body does not contain phase 010',
    iteration: 5,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The unresolved doc reference fails a gate',
    reason: 'no CI job and no validate.sh path invokes check_readme_references.py',
    iteration: 5,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-005.jsonl'), delta.join('\n') + '\n');
console.log('iter-005 record + delta written; delta lines', delta.length);
