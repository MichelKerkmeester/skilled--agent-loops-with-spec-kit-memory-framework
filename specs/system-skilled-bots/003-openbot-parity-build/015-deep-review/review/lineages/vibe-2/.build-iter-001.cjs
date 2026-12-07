// Iteration 1 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const dir = 'specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/lineages/vibe-2';
const now = new Date().toISOString();

const findings = [
  { id: 'V2-R1-P1-001', severity: 'P1', cls: 'docs-truth', title: 'The delivery.ts row states one channel where the module declares five', file: '.skilled/skills/system-skilled-bots/runtime/lib/README.md:74', seeded: ['F005', 'F010'] },
  { id: 'V2-R1-P1-002', severity: 'P1', cls: 'docs-truth', title: 'The runner.ts row drops two steps from the fixed order it claims to state', file: '.skilled/skills/system-skilled-bots/runtime/lib/README.md:73', seeded: ['F009'] },
  { id: 'V2-R1-P1-003', severity: 'P1', cls: 'docs-truth', title: 'The FILES table omits three modules, apps.ts among them', file: '.skilled/skills/system-skilled-bots/runtime/lib/README.md:87-89', seeded: ['F008'] },
  { id: 'V2-R1-P2-001', severity: 'P2', cls: 'docs-truth', title: 'The stale module count in the overview', file: '.skilled/skills/system-skilled-bots/runtime/lib/README.md:15', seeded: ['F007'] },
  { id: 'V2-R1-P2-002', severity: 'P2', cls: 'correctness', title: 'The chat pre-check measures a prompt without the blocks the real dispatch adds', file: '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581-584', seeded: [] },
];

const rec = {
  type: 'iteration',
  iteration: 1,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 1,
  status: 'complete',
  focus: 'Frontier node F-1-002: correctness',
  frontierNodeId: 'F-1-002',
  dimensions: ['correctness'],
  filesReviewed: [
    'specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md:1-264',
    '.skilled/skills/system-skilled-bots/runtime/lib/README.md:15,60-90',
    '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:321-331,400-527',
    '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:5-6,1057,1370-1400,1495-1545',
    '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:480-600',
    '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:48-65',
    '.skilled/skills/system-skilled-bots/runtime/lib/posture.ts:1-143',
    '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-80',
    '.skilled/skills/system-skilled-bots/runtime/lib/memory.ts:165-195',
    '.skilled/skills/system-skilled-bots/runtime/lib/skills.ts:275-285',
    '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545',
  ],
  findingsCount: 5,
  findingsSummary: { P0: 0, P1: 3, P2: 2 },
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
    summary: { required: 2, executed: 2, pass: 1, partial: 1, fail: 0, blocked: 0, notApplicable: 0, gatingFailures: 0 },
    results: [
      {
        protocolId: 'spec_code',
        status: 'pass',
        gateClass: 'hard',
        applicable: true,
        evidence: [
          'specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md:1-264',
          '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:448-527',
        ],
        summary: 'The nine-block order, the two label sentences, the escape pattern and the 32,000 bound all match the contract.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary: 'Five of the 24 seeded rows reached and confirmed (F005, F007, F008, F009, F010); 19 not yet reached.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'All five findings are new to this lineage and none refines an earlier one, so the weighted new total equals the weighted total: (3x5 + 2x1) / 17 = 1.0. Four of the five confirm seeded rows filed by phases 013 and 014, which this lineage had not yet reached.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A 380-file spec-folder target with a fixed prompt contract and a runtime seam to audit.',
    evidenceRefs: ['specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md:1'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/skills/system-skilled-bots/runtime/lib/README.md',
      '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/posture.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/memory.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/skills.ts',
      '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts',
      'specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md',
    ],
    selectionReason: 'The frontier node F-1-002 scope, plus the module README that inventories it.',
    discoveryMethods: ['direct_read', 'exact_search', 'programmatic_count'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:74'],
  },
  searchCoverage: {
    requiredBugClasses: ['docs_truth', 'prompt_composition', 'env_allowlist'],
    covered: ['docs_truth', 'prompt_composition', 'env_allowlist'],
    ruledOut: ['prompt_composition', 'env_allowlist'],
    deferred: ['secret_scan_path', 'worktree_keep_remove'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-001',
      dimension: 'correctness',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts'],
      bugClass: 'prompt_composition',
      hypothesis: "The builder's block order diverges from contracts/prompt-sections.md.",
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:448-527',
          result: "The nine blocks are in the contract's order and an absent block contributes no line.",
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:463-508'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The builder matches the contract on order, labels, escape and bound.',
      ruledOutReason: 'verified by direct read of both sides',
    },
    {
      id: 'SL-002',
      dimension: 'correctness',
      targetRefs: ['.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts'],
      bugClass: 'env_allowlist',
      hypothesis: 'A caller can slip PATH or an arbitrary secret past the per-kind env filter.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1500-1545',
          result: 'assertDispatchEnvAllowed refuses a dispatchEnv key outside the kind list and the caller namespace.',
          evidenceRefs: [
            '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1515',
            '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:1520-1534',
          ],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The caller namespace is bounded to UTCP_CONFIG_FILE and SKILLED_BOT_SECRET_ keys.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-003',
      dimension: 'correctness',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md'],
      bugClass: 'docs_truth',
      hypothesis: 'A README row names a shape the module it describes does not have.',
      searchActions: [
        {
          method: 'programmatic_count',
          queryOrPath: 'runtime/lib/*.ts against the README FILES table',
          result: '51 files, 48 table rows, three modules absent.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/README.md:87-89'],
        },
      ],
      disposition: 'finding',
      rationale: 'Three modules are absent from the inventory, apps.ts among them.',
      linkedFindingId: 'V2-R1-P1-003',
    },
    {
      id: 'SL-004',
      dimension: 'correctness',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts'],
      bugClass: 'prompt_composition',
      hypothesis: 'The chat pre-check measures a different prompt than the dispatch does.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581-584',
          result: 'The pre-check passes no workingPlace, checkoutRoot, memoryBlocks or skillBlocks.',
          evidenceRefs: [
            '.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581-584',
            '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1509-1518',
          ],
        },
      ],
      disposition: 'finding',
      rationale: 'The pre-check under-counts, so a message can be stored and then refused at dispatch.',
      linkedFindingId: 'V2-R1-P2-002',
    },
  ],
};

fs.writeFileSync(dir + '/.iter-001-record.json', JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 1,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'Four docs-truth defects and one correctness gap; no P0. The prompt-composition contract is implemented as written.',
    iteration: 1,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The prompt block order diverges from contracts/prompt-sections.md',
    reason: 'dispatch.ts:463-508 lists the blocks in the contract order',
    iteration: 1,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A caller can slip PATH or an arbitrary secret past the per-kind env filter',
    reason: 'executor-audit.ts:1515,1520-1534 bounds the caller namespace',
    iteration: 1,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'fitConversation can leave a half-rendered conversation block',
    reason: 'dispatch.ts:400-417 removes whole lines then the whole block',
    iteration: 1,
  }),
);
fs.writeFileSync(dir + '/deltas/iter-001.jsonl', delta.join('\n') + '\n');
console.log('record + delta written; delta lines', delta.length);
