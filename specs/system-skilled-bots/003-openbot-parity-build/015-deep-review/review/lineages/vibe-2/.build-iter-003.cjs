// Iteration 3 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R3-P2-001',
    severity: 'P2',
    cls: 'correctness',
    title: 'A read cancelled at quit is classified as a timeout',
    file: '.skilled/crates/bots-tui/src/cli.rs:277',
    seeded: [],
  },
];

const rec = {
  type: 'iteration',
  iteration: 3,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 3,
  status: 'complete',
  focus: 'Frontier node F-1-007: correctness',
  frontierNodeId: 'F-1-007',
  dimensions: ['correctness'],
  filesReviewed: [
    '.skilled/crates/bots-tui/README.md:1-247',
    '.skilled/crates/bots-tui/src/README.md:75-85',
    '.skilled/crates/bots-tui/src/view/README.md:48-54',
    '.skilled/crates/bots-tui/tests/README.md:46-65',
    '.skilled/crates/bots-tui/src/lib.rs:60-215',
    '.skilled/crates/bots-tui/src/cli.rs:165-305,358-447,474-545,795-835',
    '.skilled/crates/bots-tui/src/keys.rs:1-130,564-590',
    '.skilled/crates/bots-tui/src/state.rs:439-448',
    '.skilled/crates/bots-tui/src/terminal.rs:120-190',
    '.skilled/crates/bots-tui/tests/panes/support.rs:27-70',
    '.skilled/bin/bots.cjs:1975-2020',
    '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141',
    '.github/workflows/bots-runtime.yml:176-195',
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
    affectedSurfaceHints: [f.file.split(':')[0], '.skilled/crates/bots-tui/src/state.rs'],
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
          '.skilled/crates/bots-tui/src/lib.rs:88-96',
          '.skilled/skills/system-skilled-bots/runtime/lib/contract.ts:15',
          '.skilled/bin/bots.cjs:2001',
        ],
        summary: 'The crate CONTRACT 1 is the runtime PAYLOAD_CONTRACT 1, and the ui verb reads the version line the crate prints.',
      },
      {
        protocolId: 'checklist_evidence',
        status: 'partial',
        gateClass: 'hard',
        applicable: true,
        evidence: ['specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json'],
        summary: 'Six of the 24 seeded rows reached and confirmed (F005, F007, F008, F009, F010, F013); 18 not yet reached. No seeded row names the crate.',
      },
    ],
  },
  newFindingsRatio: 1.0,
  noveltyJustification:
    'The one finding is new to this lineage and refines nothing earlier, so the weighted new total equals the weighted total: 1x1 / 1 = 1.0. No seeded row names the crate, so this iteration confirms and refutes none of the 24.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A 13,000-line Rust crate whose docs, payload shapes and exit codes are all claims about a TypeScript runtime it cannot import.',
    evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:41', '.skilled/skills/system-skilled-bots/runtime/lib/contract.ts:15'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/crates/bots-tui/README.md',
      '.skilled/crates/bots-tui/src/README.md',
      '.skilled/crates/bots-tui/src/view/README.md',
      '.skilled/crates/bots-tui/tests/README.md',
      '.skilled/crates/bots-tui/src/lib.rs',
      '.skilled/crates/bots-tui/src/cli.rs',
      '.skilled/crates/bots-tui/src/keys.rs',
      '.skilled/crates/bots-tui/src/state.rs',
      '.skilled/crates/bots-tui/src/terminal.rs',
      '.skilled/bin/bots.cjs',
      '.github/workflows/bots-runtime.yml',
    ],
    selectionReason: 'The F-1-007 correctness dimension: the crate is the surface the ui verb starts, so its exit codes, payload shapes and doc claims are the contract between the two.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/crates/bots-tui/src/view/panes.rs'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:277'],
  },
  searchCoverage: {
    requiredBugClasses: ['misclassified_error', 'doc_code_drift', 'stale_payload_shape', 'cross_phase_copy_drift'],
    covered: ['misclassified_error', 'doc_code_drift', 'stale_payload_shape', 'cross_phase_copy_drift'],
    ruledOut: ['doc_code_drift', 'stale_payload_shape', 'cross_phase_copy_drift'],
    deferred: ['pty_smoke_release_run'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-009',
      dimension: 'correctness',
      targetRefs: ['.skilled/crates/bots-tui/src/cli.rs'],
      bugClass: 'misclassified_error',
      hypothesis: 'A read stopped for one reason is reported under the kind of another.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/cli.rs:265-300',
          result: 'Stop::Cancel builds a ReadError whose kind is FailKind::Timeout while its line says stopped at quit.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:277-280', '.skilled/crates/bots-tui/src/state.rs:444-445'],
        },
        {
          method: 'exact_search',
          queryOrPath: 'FailKind::Timeout over src/ and tests/',
          result: 'Two construction sites and two test assertions; no production consumer branches on the kind.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:271', '.skilled/crates/bots-tui/src/cli.rs:824'],
        },
      ],
      disposition: 'finding',
      rationale: 'The kind is documented as a deadline and the cancel arm is not one; inert today, load-bearing for any retry-on-timeout rule.',
      linkedFindingId: 'V2-R3-P2-001',
    },
    {
      id: 'SL-010',
      dimension: 'correctness',
      targetRefs: [
        '.skilled/crates/bots-tui/src/README.md',
        '.skilled/crates/bots-tui/src/view/README.md',
        '.skilled/crates/bots-tui/tests/README.md',
      ],
      bugClass: 'doc_code_drift',
      hypothesis: 'A README names a symbol the module it is listed against does not declare.',
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'every backticked identifier in the four READMEs symbol columns, grepped against the named file',
          result: 'All 96 identifiers resolve; the one apparent miss (Alt+4) is an extraction false positive for Key::Alt(4).',
          evidenceRefs: ['.skilled/crates/bots-tui/src/README.md:75-85', '.skilled/crates/bots-tui/src/keys.rs:45'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every documented symbol exists in the module it is listed against.',
      ruledOutReason: 'verified by mechanical extraction and direct read',
    },
    {
      id: 'SL-011',
      dimension: 'correctness',
      targetRefs: ['.skilled/crates/bots-tui/README.md', '.skilled/crates/bots-tui/src/lib.rs'],
      bugClass: 'doc_code_drift',
      hypothesis: 'The README documents a flag or exit code the binary does not implement.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/lib.rs:105-215 against README.md:101,105-112,189-201',
          result: 'Five flags parsed and all five documented; exit codes 0, 1, 2, 101 and 128+N all match main_with and main.rs.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/lib.rs:108-114', '.skilled/crates/bots-tui/src/lib.rs:178-197'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Every documented flag and exit code is implemented as described.',
      ruledOutReason: 'verified by direct read',
    },
    {
      id: 'SL-012',
      dimension: 'correctness',
      targetRefs: ['.skilled/crates/bots-tui/tests/fixtures/payloads', '.skilled/crates/bots-tui/design'],
      bugClass: 'cross_phase_copy_drift',
      hypothesis: 'A copy two phases both write has drifted from its packet source.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: 'diff of design/mockups.md, design/chat-mockups.md and the four payload samples against their phase 003 and phase 010 sources',
          result: 'All six diffs are empty.',
          evidenceRefs: ['.github/workflows/bots-runtime.yml:186-190'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The shipped copies are byte-equal to the packet sources the CI job compares.',
      ruledOutReason: 'verified by diff',
    },
    {
      id: 'SL-013',
      dimension: 'correctness',
      targetRefs: ['.skilled/crates/bots-tui/src/cli.rs', '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts'],
      bugClass: 'misclassified_error',
      hypothesis: 'A chat send reports a refused send as sent.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/cli.rs:521-524 against runner.ts:134-141',
          result: 'Exit 2 and 4 are errors; 0 and 5 are successes, which is usage/refused against completed/awaitingDecision.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:521-524', '.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'A send that parks on a decision is a successful send, and a refusal is an error.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-003-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 3,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One inert misclassification in 13,000 lines; no P0 and no P1. The crate docs, payload shapes, exit codes and cross-phase copies all hold.',
    iteration: 3,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A README names a symbol the module it is listed against does not declare',
    reason: 'all 96 identifiers in the four READMEs symbol columns resolve in the named file',
    iteration: 3,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'The README documents a flag or exit code the binary does not implement',
    reason: 'lib.rs:108-114 parses five flags and all five are documented; lib.rs:178-197 and main.rs:9 match the exit table',
    iteration: 3,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A copy two phases both write has drifted from its packet source',
    reason: 'all six diffs at .github/workflows/bots-runtime.yml:186-190 are empty',
    iteration: 3,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A chat send reports a refused send as sent',
    reason: 'cli.rs:521-524 treats exit 4 as an error and only 0 and 5 reach ChatOk',
    iteration: 3,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-003.jsonl'), delta.join('\n') + '\n');
console.log('iter-003 record + delta written; delta lines', delta.length);
