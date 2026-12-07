// Iteration 2 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const dir = 'specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/lineages/vibe-2';
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R2-P1-001',
    severity: 'P1',
    cls: 'cross-phase-consistency',
    title: 'The checker passes an apps declaration the runner will refuse',
    file: '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265',
    seeded: ['F013'],
  },
  {
    id: 'V2-R2-P2-001',
    severity: 'P2',
    cls: 'security',
    title: 'A restored tree config loses the mode it had',
    file: '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84',
    seeded: [],
  },
];

const rec = {
  type: 'iteration',
  iteration: 2,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 2,
  status: 'complete',
  focus: 'Frontier node F-1-002: security',
  frontierNodeId: 'F-1-002',
  dimensions: ['security'],
  filesReviewed: [
    '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-216',
    '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:256-470,615-737',
    '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:100-475',
    '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:652-835,1330-1350,1580-1610',
    '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:740-830',
    '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:110-130,240-275,300-346',
    '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:150-200,300-330,1500-1545',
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
          '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:1-20',
          '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1341-1345',
        ],
        summary: 'The module header states the contract the runner implements; the checker is the surface that departs from it.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary: 'Six of the 24 seeded rows reached and confirmed (F005, F007, F008, F009, F010, F013); 18 not yet reached.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'Both findings are new to this lineage and neither refines an earlier one, so the weighted new total equals the weighted total: (1x5 + 1x1) / 6 = 1.0. One confirms seeded row F013; the other is a mode-widening the seeded rows do not name.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A 380-file spec-folder target with two surfaces that both decide one declaration.',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:6-7'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts',
      '.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts',
      '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs',
      '.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts',
    ],
    selectionReason: 'The trust boundaries the F-1-002 security dimension names: secrets, worktrees and connector reach.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265'],
  },
  searchCoverage: {
    requiredBugClasses: ['secret_exposure', 'path_escape', 'cross_surface_disagreement'],
    covered: ['secret_exposure', 'path_escape', 'cross_surface_disagreement'],
    ruledOut: ['secret_exposure', 'path_escape'],
    deferred: ['vault_backend_handling'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-005',
      dimension: 'security',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts'],
      bugClass: 'secret_exposure',
      hypothesis: 'A notice carrying a stored value is sent on a channel.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:338-345,447-460',
          result: 'A literal hit, a secret-in-output cause and an unreadable vault each withhold the send.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:338', '.skilled/skills/system-skilled-bots/runtime/lib/delivery.ts:447-460'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every path that would send checks the text form first and withholds on a hit.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-006',
      dimension: 'security',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts'],
      bugClass: 'path_escape',
      hypothesis: 'A shared path links a source outside the checkout, or a tree with only ignored changes is removed.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:414-470,670-700',
          result: 'A source outside the checkout is skipped, an absolute workspace link is refused, and ignored changes keep the tree.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:437', '.skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:688'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Both the link path and the removal path refuse rather than proceed.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-007',
      dimension: 'security',
      targetRefs: ['.skilled/skills/system-skilled-bots/scripts/bot-check.cjs'],
      bugClass: 'cross_surface_disagreement',
      hypothesis: 'The checker and the runner decide one apps declaration differently.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:257-266',
          result: 'An unreadable or missing config is reported at info level, which leaves the exit code 0.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:264-265', '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1341-1342'],
        },
      ],
      disposition: 'finding',
      rationale: 'The checker passes a declaration the runner refuses, contradicting apps.ts:6-7.',
      linkedFindingId: 'V2-R2-P1-001',
    },
    {
      id: 'SL-008',
      dimension: 'security',
      targetRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/apps.ts'],
      bugClass: 'secret_exposure',
      hypothesis: 'The run UTCP copy resolves a variable and so carries a credential.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:96-108',
          result: 'env_file_path is rewritten to an absolute path and no file is read, so the copy holds a path and never a value.',
          evidenceRefs: ['.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:100-106'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The copy carries a path, not a value.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(dir + '/.iter-002-record.json', JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 2,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One cross-phase disagreement and one mode-widening; no P0. The secret, worktree and connector-reach boundaries hold.',
    iteration: 2,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A notice carrying a stored value is sent on a channel',
    reason: 'delivery.ts:338,447-460 withholds on a literal hit, on secret-in-output and on an unreadable vault',
    iteration: 2,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A shared path links a source outside the checkout, or a tree with only ignored changes is removed',
    reason: 'isolation.ts:437 skips an outside source and isolation.ts:688 keeps an ignored-changes tree',
    iteration: 2,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The run UTCP copy resolves a variable and so carries a credential',
    reason: 'apps.ts:100-106 rewrites a path and reads no file',
    iteration: 2,
  }),
);
fs.writeFileSync(dir + '/deltas/iter-002.jsonl', delta.join('\n') + '\n');
console.log('iter-002 record + delta written; delta lines', delta.length);
