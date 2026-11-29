// Iteration 6 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R6-P2-001',
    severity: 'P2',
    cls: 'traceability',
    title: 'The FLAGS section lists two of the five flags the binary parses',
    file: '.skilled/crates/bots-tui/README.md:105',
    seeded: [],
  },
];

const rec = {
  type: 'iteration',
  iteration: 6,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 6,
  status: 'complete',
  focus: 'Frontier node F-1-007: traceability',
  frontierNodeId: 'F-1-007',
  dimensions: ['traceability'],
  filesReviewed: [
    '.skilled/crates/bots-tui/README.md:85-201',
    '.skilled/crates/bots-tui/src/lib.rs:100-215',
    '.skilled/crates/bots-tui/src/keys.rs:1-130,240-260,300-370,560-600,1280-1320',
    '.skilled/crates/bots-tui/src/view/overlay.rs:140-165',
    '.skilled/bin/bots.cjs:1975-2020',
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
        evidence: ['.skilled/crates/bots-tui/README.md:114-157', '.skilled/crates/bots-tui/src/keys.rs:1-130', '.skilled/crates/bots-tui/src/keys.rs:244'],
        summary: 'Every key row resolves in the context it names, including the too-small screen row against keys.rs:244 and the assertion at keys.rs:1312.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary: 'Ten of the 24 seeded rows reached (F003, F004, F005, F006, F007, F008, F009, F010, F011, F013); 14 not yet reached. No seeded row names the crate FLAGS section.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'The one finding is new to this lineage and refines nothing earlier, so the weighted new total equals the weighted total: 1x1 / 1 = 1.0. It is a doc-completeness gap the three earlier crate passes did not reach, not a restatement of the iteration 3 doc-truth sweep, which checked symbols rather than the flag table.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A README section whose title promises the flag set and whose table delivers a subset, against the parser that defines the set.',
    evidenceRefs: ['.skilled/crates/bots-tui/README.md:105-112', '.skilled/crates/bots-tui/src/lib.rs:108-114'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/crates/bots-tui/README.md',
      '.skilled/crates/bots-tui/src/lib.rs',
      '.skilled/crates/bots-tui/src/keys.rs',
      '.skilled/crates/bots-tui/src/view/overlay.rs',
      '.skilled/bin/bots.cjs',
    ],
    selectionReason: 'The F-1-007 traceability dimension: the README is the crate doc a reader trusts for the flag set, the key table and the exit codes, and each claim has one implementing surface.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/crates/bots-tui/src/theme.rs'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/crates/bots-tui/README.md:105-112'],
  },
  searchCoverage: {
    requiredBugClasses: ['doc_omits_code', 'doc_names_absent_code', 'stale_key_table', 'stale_exit_table'],
    covered: ['doc_omits_code', 'doc_names_absent_code', 'stale_key_table', 'stale_exit_table'],
    ruledOut: ['doc_names_absent_code', 'stale_key_table', 'stale_exit_table'],
    deferred: ['F001', 'F002', 'F014', 'F015', 'F016', 'F017', 'F018', 'F019', 'F020', 'F021', 'F022', 'F023', 'F024'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-022',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/README.md', '.skilled/crates/bots-tui/src/lib.rs'],
      bugClass: 'doc_omits_code',
      hypothesis: 'The FLAGS section lists fewer flags than the parser accepts.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/README.md:105-112 against src/lib.rs:108-114',
          result: 'The table lists --mono and --ascii; the parser accepts --repo, --skilled-tree, --mono, --ascii and --version.',
          evidenceRefs: ['.skilled/crates/bots-tui/README.md:107-110', '.skilled/crates/bots-tui/src/lib.rs:108-114'],
        },
        {
          method: 'exact_search',
          queryOrPath: '--repo, --skilled-tree and --version in README.md',
          result: 'All three are documented elsewhere in the file, so no flag is undocumented; the gap is the section that promises the list.',
          evidenceRefs: ['.skilled/crates/bots-tui/README.md:101', '.skilled/crates/bots-tui/README.md:189-201'],
        },
      ],
      disposition: 'finding',
      rationale: 'The section a reader goes to for the flag set answers with the display subset and carries no qualifier.',
      linkedFindingId: 'V2-R6-P2-001',
    },
    {
      id: 'SL-023',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/README.md', '.skilled/crates/bots-tui/src/keys.rs'],
      bugClass: 'stale_key_table',
      hypothesis: 'The KEYS table names a binding the code lacks, or omits one it has.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/README.md:114-157 against src/keys.rs:1-130,240-260,300-370',
          result: 'Every row resolves in the context it names, including the too-small screen row against keys.rs:244.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/keys.rs:244', '.skilled/crates/bots-tui/src/keys.rs:1312'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The key table matches the key table in the code.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-024',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/src/view/overlay.rs', '.skilled/crates/bots-tui/src/keys.rs'],
      bugClass: 'doc_names_absent_code',
      hypothesis: 'The overlay can draw a numbered option the key table cannot reach.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/view/overlay.rs:140-165 against src/keys.rs:335',
          result: 'The overlay takes nine options and numbers them from one; a tenth becomes a more line pointing at the CLI.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/view/overlay.rs:145-152', '.skilled/crates/bots-tui/src/keys.rs:335'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The nine-option cap and the digit binding agree.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-025',
      dimension: 'traceability',
      targetRefs: ['.skilled/crates/bots-tui/README.md', '.skilled/crates/bots-tui/src/lib.rs'],
      bugClass: 'stale_exit_table',
      hypothesis: 'The exit-code table names a code the binary does not return.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/README.md:189-201 against src/lib.rs:178-197 and src/main.rs:9',
          result: 'The binary returns 0, 1 and 2, passes the code out through main, and 101 is the panic default.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:178-197', '.skilled/crates/bots-tui/src/main.rs:9'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every documented code is one the binary returns.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-006-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 6,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One doc-completeness gap; no P0 and no P1. The key table, the exit-code table and the overlay option cap all match the code.',
    iteration: 6,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The KEYS table names a binding the code lacks, or omits one it has',
    reason: 'every row resolves in the context it names, including the too-small screen row against keys.rs:244',
    iteration: 6,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The overlay can draw a numbered option the key table cannot reach',
    reason: 'overlay.rs:145-152 takes nine and keys.rs:335 binds a digit',
    iteration: 6,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The exit-code table names a code the binary does not return',
    reason: 'lib.rs:178-197 returns 0, 1 and 2, main.rs:9 passes the code out, and 101 is the panic default',
    iteration: 6,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-006.jsonl'), delta.join('\n') + '\n');
console.log('iter-006 record + delta written; delta lines', delta.length);
