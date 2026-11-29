// Iteration 9 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R9-P1-001',
    severity: 'P1',
    cls: 'traceability',
    title: 'Four capabilities the build added have no operator scenario',
    file: '.skilled/skills/system-skilled-bots/manual-testing-playbook/',
    seeded: ['F021', 'F022', 'F023', 'F024'],
  },
  {
    id: 'V2-R9-P2-001',
    severity: 'P2',
    cls: 'maintainability',
    title: 'The hub pins the literal word order run the bot <id>',
    file: '.skilled/skills/system-skilled-bots/hub-router.json:59',
    seeded: ['F019'],
  },
  {
    id: 'V2-R9-P2-002',
    severity: 'P2',
    cls: 'maintainability',
    title: "The shipped trigger index does not carry the crate's bots-ui trigger phrase",
    file: '.skilled/skills/system-spec-kit/runtime/data/trigger-index.json:1',
    seeded: ['F020'],
  },
  {
    id: 'V2-R9-P2-003',
    severity: 'P2',
    cls: 'maintainability',
    title: "The hub's stage-one vocabulary is a closed list of exact phrases",
    file: '.skilled/skills/system-skilled-bots/graph-metadata.json:44',
    seeded: ['F015', 'F016', 'F017', 'F018'],
  },
];

const rec = {
  type: 'iteration',
  iteration: 9,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 9,
  status: 'complete',
  focus: 'Cross-reference fallback: the remaining seeded rows',
  dimensions: ['traceability', 'maintainability'],
  filesReviewed: [
    '.skilled/skills/system-skilled-bots/manual-testing-playbook/ (59 files, grepped)',
    '.skilled/skills/system-skilled-bots/hub-router.json:1-120',
    '.skilled/skills/system-skilled-bots/graph-metadata.json:30-60',
    '.skilled/skills/system-spec-kit/runtime/data/trigger-index.json',
    '.skilled/crates/bots-tui/README.md:1-12',
  ],
  findingsCount: 4,
  findingsSummary: { P0: 0, P1: 1, P2: 3 },
  findingsNew: findings.map((f) => f.id),
  findingDetails: findings.map((f) => ({
    id: f.id,
    severity: f.severity,
    title: f.title,
    file: f.file,
    findingClass: f.cls,
    scopeProof: 'both sides inside reviewScopeFiles',
    affectedSurfaceHints: [f.file.split(':')[0]],
    seededFindingIds: f.seeded,
  })),
  traceabilityChecks: {
    summary: { required: 2, executed: 2, pass: 2, partial: 0, fail: 0, blocked: 0, notApplicable: 0, gatingFailures: 0 },
    results: [
      {
        protocolId: 'spec_code',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['.skilled/skills/system-skilled-bots/manual-testing-playbook/', '.skilled/crates/bots-tui/README.md:105-112'],
        summary: 'Each of the four uncovered capabilities is documented on a shipped surface, so the gap is operator proof rather than documentation.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary:
          'All 24 seeded rows are reached: F001 to F024. F001/F002, F003/F004, F005/F010 and F007/F008 are duplicate pairs and are filed once each.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'All four findings are new to this lineage and refine nothing earlier, so the weighted new total equals the weighted total: (1x5 + 3x1) / 8 = 1.0. They close the checklist_evidence protocol by reaching the last eleven seeded rows, and three of the four group duplicate rows into one finding each.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A playbook corpus and two routing tables, where the claim is about what is absent rather than what is wrong.',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/manual-testing-playbook/', '.skilled/skills/system-skilled-bots/graph-metadata.json:44'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/skills/system-skilled-bots/manual-testing-playbook/',
      '.skilled/skills/system-skilled-bots/hub-router.json',
      '.skilled/skills/system-skilled-bots/graph-metadata.json',
      '.skilled/skills/system-spec-kit/runtime/data/trigger-index.json',
      '.skilled/crates/bots-tui/README.md',
    ],
    selectionReason:
      'The cross-reference fallback: the last eleven seeded rows name the playbook corpus, the hub router, the graph metadata and the trigger index.',
    discoveryMethods: ['exact_search', 'direct_read'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/feature-catalog/'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/graph-metadata.json:44'],
  },
  searchCoverage: {
    requiredBugClasses: ['missing_scenario', 'pinned_word_order', 'stale_trigger_index', 'closed_vocabulary'],
    covered: ['missing_scenario', 'pinned_word_order', 'stale_trigger_index', 'closed_vocabulary'],
    ruledOut: [],
    deferred: [],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-032',
      dimension: 'traceability',
      targetRefs: ['.skilled/skills/system-skilled-bots/manual-testing-playbook/'],
      bugClass: 'missing_scenario',
      hypothesis: 'A capability the build added has no operator scenario.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: '--full-access, channel unlink, --conversation, --ascii, NO_COLOR, ui-contract-mismatch over the 59 playbook files',
          result: 'None appears in any file; only ui-not-built is covered, in two files.',
          evidenceRefs: ['manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md:64'],
        },
      ],
      disposition: 'finding',
      rationale: 'Four capabilities documented on shipped surfaces have no operator proof.',
      linkedFindingId: 'V2-R9-P1-001',
    },
    {
      id: 'SL-033',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-skilled-bots/hub-router.json'],
      bugClass: 'pinned_word_order',
      hypothesis: 'The router pins one word order for a run request.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/hub-router.json:1-120',
          result: 'The aliases carry run the bot, run the bot once and chat with the bot as literal phrases.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/hub-router.json:59'],
        },
      ],
      disposition: 'finding',
      rationale: 'The natural run <id> bot order matches no alias.',
      linkedFindingId: 'V2-R9-P2-001',
    },
    {
      id: 'SL-034',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-spec-kit/runtime/data/trigger-index.json'],
      bugClass: 'stale_trigger_index',
      hypothesis: 'The shipped trigger index does not carry a new doc trigger phrase.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'terminal-screen, bots-ui and conversation over the 4.6 MB index',
          result: 'terminal-screen and conversation are present; bots-ui is absent.',
          evidenceRefs: ['.skilled/crates/bots-tui/README.md:4-7'],
        },
      ],
      disposition: 'finding',
      rationale: 'The crate declares bots-ui trigger phrases the index does not carry.',
      linkedFindingId: 'V2-R9-P2-002',
    },
    {
      id: 'SL-035',
      dimension: 'maintainability',
      targetRefs: ['.skilled/skills/system-skilled-bots/graph-metadata.json'],
      bugClass: 'closed_vocabulary',
      hypothesis: "The hub's stage-one vocabulary is a closed list, so a word outside it routes nowhere.",
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/graph-metadata.json:30-60',
          result: 'intent_signals is a fixed list of exact phrases.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/graph-metadata.json:44'],
        },
      ],
      disposition: 'finding',
      rationale: 'The three probe misses seeded as F016 to F018 are symptoms of the closed list.',
      linkedFindingId: 'V2-R9-P2-003',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-009-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 9,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One coverage gap and three routing-vocabulary gaps; no P0. All 24 seeded rows are now reached, which closes the checklist_evidence protocol.',
    iteration: 9,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The playbook has no terminal-screen scenario at all',
    reason: 'terminal-screen/ holds three, covering the key table, the inbox answer and the two missing-binary refusals',
    iteration: 9,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The trigger index is wholly stale',
    reason: 'it carries terminal-screen and conversation; only bots-ui is absent',
    iteration: 9,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The hub router has no run alias',
    reason: 'hub-router.json carries run the bot, run the bot once and chat with the bot',
    iteration: 9,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-009.jsonl'), delta.join('\n') + '\n');
console.log('iter-009 record + delta written; delta lines', delta.length);
