// Iteration 4 record + delta builder. Writes only inside the lineage directory.
const fs = require('fs');
const path = require('path');
const dir = __dirname;
const now = new Date().toISOString();

const findings = [
  {
    id: 'V2-R4-P2-001',
    severity: 'P2',
    cls: 'security',
    title: "A chat send's stderr file is world-readable in the shared temp directory",
    file: '.skilled/crates/bots-tui/src/cli.rs:476',
    seeded: [],
  },
];

const rec = {
  type: 'iteration',
  iteration: 4,
  mode: 'review',
  target_agent: 'deep-review',
  agent_definition_loaded: true,
  resolved_route: 'Resolved route: mode=review target_agent=deep-review',
  run: 4,
  status: 'complete',
  focus: 'Frontier node F-1-007: security',
  frontierNodeId: 'F-1-007',
  dimensions: ['security'],
  filesReviewed: [
    '.skilled/crates/bots-tui/src/cli.rs:83-162,449-545',
    '.skilled/crates/bots-tui/src/terminal.rs:26-30,120-230',
    '.skilled/crates/bots-tui/src/theme.rs:257-267,389-394',
    '.skilled/crates/bots-tui/src/state.rs:374-430,745-815,1840-1855',
    '.skilled/crates/bots-tui/src/view/header.rs:60-125',
    '.skilled/crates/bots-tui/src/view/footer.rs:70-85',
    '.skilled/crates/bots-tui/src/view/panes.rs:251,353,480,548,589,788-791,854-898,1032,1081-1175,1235-1239,1375-1396',
    '.skilled/crates/bots-tui/src/view/overlay.rs:56-158',
    '.skilled/bin/bots.cjs:225-230,425-450,1975-2020',
    '.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:29,84-137',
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
        evidence: ['.skilled/crates/bots-tui/src/cli.rs:83-130', '.skilled/bin/bots.cjs:225-230', '.skilled/bin/bots.cjs:425-450'],
        summary: 'Every argv the crate builds ends its options with -- before a positional, and the CLI refuses a flag-looking value for a non-free-text option.',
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
    'The one finding is new to this lineage and refines nothing earlier, so the weighted new total equals the weighted total: 1x1 / 1 = 1.0. It is the same class as iteration 2 V2-R2-P2-001 (a file created without a mode) on a different surface, so it is filed as new rather than as a refinement.',
  sessionId: 'fanout-vibe-2-1795942815799-kltu0c',
  generation: 1,
  lineageMode: 'new',
  timestamp: now,
  durationMs: 0,
  reviewDepthSchemaVersion: 2,
  reviewDepthApplicability: {
    scopeClass: 'standard',
    enforcement: 'strict',
    reason: 'A crate that spawns the CLI and draws text the CLI prints, so both the argv boundary and the terminal boundary are trust boundaries.',
    evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:476', '.skilled/crates/bots-tui/src/theme.rs:257-267'],
  },
  targetSelection: {
    selectedTargets: [
      '.skilled/crates/bots-tui/src/cli.rs',
      '.skilled/crates/bots-tui/src/terminal.rs',
      '.skilled/crates/bots-tui/src/theme.rs',
      '.skilled/crates/bots-tui/src/state.rs',
      '.skilled/crates/bots-tui/src/view/header.rs',
      '.skilled/crates/bots-tui/src/view/footer.rs',
      '.skilled/crates/bots-tui/src/view/panes.rs',
      '.skilled/crates/bots-tui/src/view/overlay.rs',
      '.skilled/bin/bots.cjs',
    ],
    selectionReason: 'The F-1-007 security dimension: the crate builds the argv the CLI parses and draws the text the CLI prints, so those two boundaries are where a value crosses from a bot into the operator.',
    discoveryMethods: ['direct_read', 'exact_search'],
    omittedHighRiskTargets: ['.skilled/crates/bots-tui/src/data.rs'],
    graphStatus: 'unavailable',
    semanticSearchStatus: 'unavailable',
    evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:476-479'],
  },
  searchCoverage: {
    requiredBugClasses: ['argv_injection', 'terminal_escape_injection', 'temp_file_exposure', 'signal_handler_safety'],
    covered: ['argv_injection', 'terminal_escape_injection', 'temp_file_exposure', 'signal_handler_safety'],
    ruledOut: ['argv_injection', 'terminal_escape_injection', 'signal_handler_safety'],
    deferred: ['pty_smoke_release_run'],
    blocked: [],
    graphCoverageMode: 'graphless_fallback',
  },
  searchLedger: [
    {
      id: 'SL-014',
      dimension: 'security',
      targetRefs: ['.skilled/crates/bots-tui/src/cli.rs', '.skilled/bin/bots.cjs'],
      bugClass: 'argv_injection',
      hypothesis: 'A bot id, item id or chat draft is read as a flag by the CLI.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/cli.rs:83-130 against .skilled/bin/bots.cjs:225-230,425-450',
          result: 'Every positional follows --, and the CLI refuses a value starting with - for a non-free-text option.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:100', '.skilled/crates/bots-tui/src/cli.rs:127', '.skilled/bin/bots.cjs:227'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Neither side can turn a value into a flag.',
      ruledOutReason: 'verified by direct read of both parsers',
    },
    {
      id: 'SL-015',
      dimension: 'security',
      targetRefs: ['.skilled/crates/bots-tui/src/theme.rs', '.skilled/crates/bots-tui/src/view'],
      bugClass: 'terminal_escape_injection',
      hypothesis: "A bot's text reaches the buffer with a control character intact.",
      searchActions: [
        {
          method: 'exact_search',
          queryOrPath: 'printable( over src/',
          result: 'Every untrusted string in panes.rs and overlay.rs passes through printable; header.rs builds only fixed words and numbers.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/theme.rs:257-267', '.skilled/crates/bots-tui/src/view/footer.rs:78'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'Control characters and both bidi override ranges are replaced before any Span is built.',
      ruledOutReason: 'verified by call-site sweep',
    },
    {
      id: 'SL-016',
      dimension: 'security',
      targetRefs: ['.skilled/crates/bots-tui/src/cli.rs'],
      bugClass: 'temp_file_exposure',
      hypothesis: "A child's stderr is written to a file another local user can read.",
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/cli.rs:449-462,474-520',
          result: 'The file is created in std::env::temp_dir() with create_new(true) and no mode, so it takes 0o666 less the umask.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/cli.rs:455', '.skilled/crates/bots-tui/src/cli.rs:476-479'],
        },
      ],
      disposition: 'finding',
      rationale: 'The write side is safe from a planted symlink but the read side is not bounded.',
      linkedFindingId: 'V2-R4-P2-001',
    },
    {
      id: 'SL-017',
      dimension: 'security',
      targetRefs: ['.skilled/crates/bots-tui/src/terminal.rs'],
      bugClass: 'signal_handler_safety',
      hypothesis: 'The signal handler is not async-signal-safe, or a suspend leaves the terminal raw.',
      searchActions: [
        {
          method: 'direct_read',
          queryOrPath: '.skilled/crates/bots-tui/src/terminal.rs:192-231',
          result: 'The handler performs one atomic store and returns; SIGTSTP is not installed but raw mode clears ISIG so the key never suspends.',
          evidenceRefs: ['.skilled/crates/bots-tui/src/terminal.rs:194-196', '.skilled/crates/bots-tui/src/terminal.rs:204'],
        },
      ],
      disposition: 'ruled_out',
      rationale: 'The handler is safe and the terminal cannot be left raw behind a stopped process.',
      ruledOutReason: 'verified by direct read',
    },
  ],
};

fs.writeFileSync(path.join(dir, '.iter-004-record.json'), JSON.stringify(rec));

const delta = [JSON.stringify(rec)];
for (const f of findings) {
  delta.push(
    JSON.stringify({
      type: 'finding',
      id: f.id,
      severity: f.severity,
      title: f.title,
      file: f.file,
      iteration: 4,
      findingClass: f.cls,
      seededFindingIds: f.seeded,
    }),
  );
}
delta.push(
  JSON.stringify({
    type: 'classification',
    detail:
      'One temp-file exposure; no P0 and no P1. The argv boundary, the terminal-escape boundary and the signal handler all hold.',
    iteration: 4,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A bot id, item id or chat draft is read as a flag by the CLI',
    reason: 'cli.rs:100,114,127 put -- before every positional and bots.cjs:227 refuses a flag-looking value',
    iteration: 4,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: "A bot's text reaches the buffer with a control character intact",
    reason: 'theme.rs:257-267 replaces control characters and both bidi ranges, and every untrusted string in view/ passes through it',
    iteration: 4,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'A planted symlink redirects the chat stderr write',
    reason: 'cli.rs:478 opens with create_new(true), which is O_EXCL and fails rather than following a link',
    iteration: 4,
  }),
);
delta.push(
  JSON.stringify({
    type: 'ruled_out',
    direction: 'Ctrl+Z leaves the terminal in raw mode',
    reason: 'terminal.rs:204 installs no SIGTSTP handler, but raw mode clears ISIG so the key never suspends',
    iteration: 4,
  }),
);
fs.writeFileSync(path.join(dir, 'deltas/iter-004.jsonl'), delta.join('\n') + '\n');
console.log('iter-004 record + delta written; delta lines', delta.length);
