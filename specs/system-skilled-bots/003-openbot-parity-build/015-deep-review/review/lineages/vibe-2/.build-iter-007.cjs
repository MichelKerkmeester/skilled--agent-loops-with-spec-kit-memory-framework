// Iteration 7 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R7-P2-001',
    severity: 'P2',
    cls: 'maintainability',
    title: 'Neither crate root declares the safety attribute the style guide requires',
    file: '.skilled/crates/bots-tui/src/lib.rs:1',
    seeded: ['F014'],
  },
];

const rec = {
  type: 'iteration',
  iteration: 7,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 7,
  status: 'complete',
  focus: 'Frontier node F-1-007: maintainability',
  frontierNodeId: 'F-1-007',
  dimensions: ['maintainability'],
  filesReviewed: [
    '.skilled/crates/bots-tui/src/lib.rs:1-12',
    '.skilled/crates/bots-tui/src/main.rs:1-12',
    '.skilled/crates/bots-tui/src/cli.rs:190-205',
    '.skilled/crates/bots-tui/src/terminal.rs:200-225,375-390',
    '.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:45-100',
  ],
  findingsCount: 1,
  findingsSummary: { P0: 0, P1: 0, P2: 1 },
  findingsNew: findings.map((f) => f.id),
  findingDetails: findings.map((f) => ({
    id: f.id,
    severity: f.severity,
    title: f.title,
    file: f.file,
    findingClass: f.cls,
    scopeProof: 'both sides inside reviewScopeFiles',
    affectedSurfaceHints: ['.skilled/crates/bots-tui/src/lib.rs', '.skilled/crates/bots-tui/src/main.rs'],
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
          '.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:52-54',
          '.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:74-76',
          '.skilled/crates/bots-tui/src/lib.rs:1-3',
        ],
        summary: 'The rule is stated for both crate kinds and the crate is the boundary kind, so the applicable attribute is deny(unsafe_op_in_unsafe_fn); neither root declares it.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary:
          'Eleven of the 24 seeded rows reached (F003, F004, F005, F006, F007, F008, F009, F010, F011, F013, F014). F014 is confirmed in part and refuted in part. 13 rows not yet reached.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'The one finding is new to this lineage and refines nothing earlier, so the weighted new total equals the weighted total: 1x1 / 1 = 1.0. It confirms the second half of seeded row F014 and refutes the first half, so it is a partial confirmation rather than a restatement.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A checklist claim about a crate root, where the rule has two forms and only one applies to a crate that calls libc.',
    evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:1-3', '.skilled/crates/bots-tui/src/terminal.rs:207-217'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/crates/bots-tui/src/lib.rs',
      '.skilled/crates/bots-tui/src/main.rs',
      '.skilled/crates/bots-tui/src/cli.rs',
      '.skilled/crates/bots-tui/src/terminal.rs',
      '.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md',
    ],
    selectionReason: 'The F-1-007 maintainability dimension: seeded row F014 names the crate root and the style guide, and both are the surfaces a follow-on change has to satisfy.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/crates/bots-tui/src/state.rs'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:1-3'],
  },
  searchCoverage: {
    requiredBugClasses: ['missing_crate_attribute', 'missing_module_header', 'undocumented_unsafe'],
    covered: ['missing_crate_attribute', 'missing_module_header', 'undocumented_unsafe'],
    ruledOut: ['missing_module_header', 'undocumented_unsafe'],
    deferred: ['F001', 'F002', 'F015', 'F016', 'F017', 'F018', 'F019', 'F020', 'F021', 'F022', 'F023', 'F024'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-026',
      dimension: 'maintainability',
      targetRefs: ['.skilled/crates/bots-tui/src/lib.rs', '.skilled/crates/bots-tui/src/main.rs'],
      bugClass: 'missing_crate_attribute',
      hypothesis: 'A crate root omits the safety attribute the style guide requires for its kind.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/lib.rs:1-12 and src/main.rs:1-12 against overview-and-file-header.md:51-54,74-76',
          result: 'Neither root carries any crate attribute; the crate calls libc::sigaction, so it is the boundary kind and needs deny(unsafe_op_in_unsafe_fn).',
          evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:1-3', '.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:53'],
        },
      ],
      disposition: 'finding',
      rationale: 'The applicable attribute is absent from both roots and the rule fixes its placement before the module header.',
      linkedFindingId: 'V2-R7-P2-001',
    },
    {
      id: 'SL-027',
      dimension: 'maintainability',
      targetRefs: ['.skilled/crates/bots-tui/src'],
      bugClass: 'missing_module_header',
      hypothesis: 'No file under src carries the mandatory MODULE header.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: '// MODULE: over .skilled/crates/bots-tui/src',
          result: '18 files carry it, lib.rs:2 and main.rs:2 among them.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:2', '.skilled/crates/bots-tui/src/main.rs:2'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The header rule is met across the crate; the style pass fixed this half of the seeded row.',
      ruledOutReason: 'verified by exact search',
    },
    {
      id: 'SL-028',
      dimension: 'maintainability',
      targetRefs: ['.skilled/crates/bots-tui/src/terminal.rs', '.skilled/crates/bots-tui/src/cli.rs'],
      bugClass: 'undocumented_unsafe',
      hypothesis: 'An unsafe block lacks a documented invariant.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: 'the five unsafe blocks at terminal.rs:207,211,217,382 and cli.rs:198',
          result: 'Each carries an adjacent SAFETY comment stating the invariant.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/terminal.rs:207', '.skilled/crates/bots-tui/src/cli.rs:198'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every block documents its invariant, which is the other half of the style guide rule.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-007-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 7,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One missing crate-root attribute; no P0 and no P1. The MODULE header rule is met across 18 files and every unsafe block documents its invariant.',
    iteration: 7,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'No file under src carries the mandatory MODULE header',
    reason: '18 files carry it, lib.rs:2 and main.rs:2 among them',
    iteration: 7,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'An unsafe block lacks a documented invariant',
    reason: 'all five blocks carry an adjacent SAFETY comment',
    iteration: 7,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The crate is a pure-core crate and so needs forbid(unsafe_code)',
    reason: 'terminal.rs:207-217 calls libc::sigaction, so it is the boundary kind and needs deny(unsafe_op_in_unsafe_fn)',
    iteration: 7,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-007.jsonl'), delta.join('\n') + '\n');
console.log('iter-007 record + delta written; delta lines', delta.length);
