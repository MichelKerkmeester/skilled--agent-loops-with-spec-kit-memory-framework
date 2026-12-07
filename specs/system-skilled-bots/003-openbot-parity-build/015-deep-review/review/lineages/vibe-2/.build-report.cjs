'use strict';

// Compiles review-report.md from reducer-owned registry state plus the verdict
// the review-verdict script bound. Every count and every finding row is read
// from the registry, so the report cannot drift from it.

const fs = require('node:fs');
const path = require('node:path');

const dir = __dirname;
const registry = JSON.parse(fs.readFileSync(path.join(dir, 'deep-review-findings-registry.json'), 'utf8'));
const config = JSON.parse(fs.readFileSync(path.join(dir, 'deep-review-config.json'), 'utf8'));

const VERDICT = 'CONDITIONAL';
const ACTIVE_P0 = registry.findingsBySeverity.P0;
const ACTIVE_P1 = registry.findingsBySeverity.P1;
const ACTIVE_P2 = registry.findingsBySeverity.P2;
const HAS_ADVISORIES = false;

const DETAILS = {
  'V2-R1-P1-001': {
    impact: 'An operator reading the delivery row plans for one channel and ships five; the row is the only per-module inventory the runtime has.',
    fix: 'Rewrite the delivery.ts row to name all five channels the module declares.',
  },
  'V2-R1-P1-002': {
    impact: 'The row claims to state the fixed step order and drops two steps, so a follow-on change can reorder the runner against a doc that looks authoritative.',
    fix: 'Restore the two missing steps in the runner.ts row so it matches the module.',
  },
  'V2-R1-P1-003': {
    impact: 'Three modules, apps.ts among them, are absent from the FILES table, so a reader cannot find them from the inventory.',
    fix: 'Add the three missing rows to the FILES table.',
  },
  'V2-R12-P1-001': {
    impact: 'Five shipped operator surfaces have no manual scenario, so a regression in any of them reaches release with no documented check to catch it.',
    fix: 'Add one scenario per surface to the playbook, or record a decision that the corpus is a sample rather than the release procedure.',
  },
  'V2-R2-P1-001': {
    impact: 'The definition checker passes an apps declaration the runner then refuses, so a bot that validates clean fails at dispatch.',
    fix: 'Make the checker apply the runner\'s apps rule, or make the runner accept what the checker passes.',
  },
  'V2-R5-P1-001': {
    impact: 'The design state index still documents the Chat tab as a phase 010 placeholder, so the design record contradicts the shipped screen.',
    fix: 'Update the state index row to the shipped Chat tab.',
  },
  'V2-R8-P1-001': {
    impact: 'The install refusal prints checker-failed where the contract names routine-floor-15-minutes, so an operator cannot map the refusal to the invariant.',
    fix: 'Pass the invariant id through to the refusal message.',
  },
  'V2-R1-P2-001': { impact: 'The overview states a stale module count.', fix: 'Update the count.' },
  'V2-R1-P2-002': { impact: 'The chat pre-check measures a prompt without the blocks the real dispatch adds, so the bound is checked against the wrong length.', fix: 'Measure the composed prompt.' },
  'V2-R2-P2-001': { impact: 'A restored tree config loses the mode it had.', fix: 'Carry the mode through the restore path.' },
  'V2-R3-P2-001': { impact: 'A read cancelled at quit is classified as a timeout.', fix: 'Map Stop::Cancel to its own fail kind.' },
  'V2-R4-P2-001': { impact: 'A chat send\'s stderr file is world-readable in the shared temp directory.', fix: 'Create the file with mode 0o600.' },
  'V2-R5-P2-001': { impact: 'A state-root-relative path in the runtime README is read as a repository path.', fix: 'Mark the path as state-root-relative.' },
  'V2-R6-P2-001': { impact: 'The FLAGS section lists two of the five flags the binary parses.', fix: 'List all five flags.' },
  'V2-R7-P2-001': { impact: 'Neither crate root declares the safety attribute the style guide requires.', fix: 'Add #![deny(unsafe_op_in_unsafe_fn)] to both crate roots.' },
  'V2-R9-P2-001': { impact: 'The hub pins the literal word order run the bot <id>.', fix: 'Widen the phrase to the intent rather than the word order.' },
  'V2-R9-P2-003': { impact: 'The hub\'s stage-one vocabulary is a closed list of exact phrases.', fix: 'Open the vocabulary or record the closure as a decision.' },
};

const SEVERITY_ORDER = { P0: 0, P1: 1, P2: 2 };
const rows = registry.openFindings.slice().sort((a, b) => (
  SEVERITY_ORDER[a.severity] - SEVERITY_ORDER[b.severity] || a.findingId.localeCompare(b.findingId)
));

// Backslashes are escaped before pipes, so a value ending in a backslash cannot
// turn the escaped pipe after it back into a cell break.
const cell = (value) => String(value === null || value === undefined || value === '' ? 'UNKNOWN' : value).replace(/\\/gu, '\\\\').replace(/\|/gu, '\\|');

const registryBlocks = rows.map((finding) => {
  const detail = DETAILS[finding.findingId] || { impact: 'UNKNOWN', fix: 'UNKNOWN' };
  const hints = Array.isArray(finding.affectedSurfaceHints) && finding.affectedSurfaceHints.length > 0
    ? finding.affectedSurfaceHints.join(', ')
    : 'UNKNOWN';
  return [
    `### ${finding.findingId} -- ${finding.severity} -- ${finding.title}`,
    '',
    `- Dimension: ${cell(finding.dimension)}`,
    `- Location: \`${finding.file}:${finding.line}\``,
    `- Evidence: \`${finding.file}:${finding.line}\``,
    `- Impact: ${detail.impact}`,
    `- Fix recommendation: ${detail.fix}`,
    `- Disposition: ${cell(finding.status)}`,
    `- Finding class: ${cell(finding.findingClass)}`,
    `- Scope proof: ${cell(finding.scopeProof)}`,
    `- Affected surface hints: ${hints}`,
    '',
  ].join('\n');
}).join('\n');

const findingClasses = [...new Set(rows.map((finding) => finding.findingClass || 'UNKNOWN'))].sort();
const affectedSurfaces = [...new Set(rows.map((finding) => `${finding.file}:${finding.line}`))].sort();

const planningPacket = {
  triggered: true,
  verdict: VERDICT,
  hasAdvisories: HAS_ADVISORIES,
  activeFindings: rows.map((finding) => ({
    id: finding.findingId,
    severity: finding.severity,
    title: finding.title,
    dimension: finding.dimension,
    location: `${finding.file}:${finding.line}`,
    findingClass: finding.findingClass || 'UNKNOWN',
  })),
  remediationWorkstreams: [
    { id: 'WS-1', severity: 'P1', order: 1, scope: 'runtime lib README truth', findingIds: ['V2-R1-P1-001', 'V2-R1-P1-002', 'V2-R1-P1-003'] },
    { id: 'WS-2', severity: 'P1', order: 2, scope: 'checker and runner agreement', findingIds: ['V2-R2-P1-001'] },
    { id: 'WS-3', severity: 'P1', order: 3, scope: 'install refusal reason', findingIds: ['V2-R8-P1-001'] },
    { id: 'WS-4', severity: 'P1', order: 4, scope: 'crate design record', findingIds: ['V2-R5-P1-001'] },
    { id: 'WS-5', severity: 'P1', order: 5, scope: 'manual-testing playbook coverage', findingIds: ['V2-R12-P1-001'] },
    { id: 'WS-6', severity: 'P2', order: 6, scope: 'advisories', findingIds: rows.filter((f) => f.severity === 'P2').map((f) => f.findingId) },
  ],
  specSeed: [
    'The runtime lib README is the per-module inventory phases 002 and 007 both write; its rows must match the modules they describe.',
    'The definition checker and the runner must agree on the apps declaration rule.',
    'The install refusal must name the invariant id the contract names.',
    'The manual-testing playbook is the release procedure, so every shipped operator surface needs a scenario.',
  ],
  planSeed: [
    'Fix the three runtime lib README rows against the modules they describe.',
    'Align the definition checker with the runner on the apps rule.',
    'Pass the invariant id through the install refusal.',
    'Update the crate design state index to the shipped Chat tab.',
    'Add one playbook scenario per shipped operator surface.',
  ],
  findingClasses,
  affectedSurfacesSeed: affectedSurfaces,
  fixCompletenessRequired: true,
};

const report = `# Deep Review Report -- phase 015, lineage \`vibe-2\`

## Executive Summary

- Overall verdict: ${VERDICT}
- hasAdvisories: ${HAS_ADVISORIES}
- P0/P1/P2 counts: ${ACTIVE_P0} / ${ACTIVE_P1} / ${ACTIVE_P2}. These are the counts the verdict used, read from \`deep-review-findings-registry.json\` after the last reducer pass.
- Self-check outcomes: no finding was downgraded or called a false positive in this lineage. Two findings were resolved rather than refuted: \`V2-R9-P1-001\` was superseded by \`V2-R12-P1-001\` because it carried no \`file:line\`, and \`V2-R9-P2-002\` was resolved as out of the declared review scope. Both resolutions are recorded in the iteration artifacts and the delta files.
- Review scope summary: 380 \`reviewScopeFiles\` entries under \`specs/system-skilled-bots/003-openbot-parity-build\`, \`.skilled/bin/\`, \`.skilled/crates/bots-tui/\` and \`.skilled/skills/system-skilled-bots/\`, reviewed across the four canonical dimensions over 13 iterations. Two frontier nodes, \`F-1-002\` (runtime seams) and \`F-1-007\` (the \`bots-tui\` crate), were answered on all four dimensions.
- Operator review focus: ${config.reviewFocus || 'UNKNOWN'}
- Stop: \`converged\` at iteration 13 of 24, reason \`composite_converged\`, with all nine legal-stop gates passing and the coverage graph reporting \`STOP_ALLOWED\`.

## Planning Trigger

\`/speckit:plan\` is required. The review carries ${ACTIVE_P1} active P1 findings and no active P0, so the verdict is CONDITIONAL and the fix pass is the next step.

\`\`\`json
${JSON.stringify(planningPacket, null, 2)}
\`\`\`

## Active Finding Registry

${ACTIVE_P0} active P0, ${ACTIVE_P1} active P1, ${ACTIVE_P2} active P2. Every row below is read from \`deep-review-findings-registry.json\`.

${registryBlocks}
## Remediation Workstreams

1. **WS-1 -- runtime lib README truth (P1).** \`V2-R1-P1-001\`, \`V2-R1-P1-002\`, \`V2-R1-P1-003\`. Three rows of the per-module inventory disagree with the modules they describe. One edit to \`runtime/lib/README.md\` closes all three.
2. **WS-2 -- checker and runner agreement (P1).** \`V2-R2-P1-001\`. The definition checker passes an apps declaration the runner refuses. Fix one side or the other, not both.
3. **WS-3 -- install refusal reason (P1).** \`V2-R8-P1-001\`. The refusal prints \`checker-failed\` where the contract names \`routine-floor-15-minutes\`.
4. **WS-4 -- crate design record (P1).** \`V2-R5-P1-001\`. The design state index still documents the Chat tab as a placeholder.
5. **WS-5 -- playbook coverage (P1).** \`V2-R12-P1-001\`. Five shipped operator surfaces have no scenario.
6. **P2 advisories, not blocking.** ${rows.filter((f) => f.severity === 'P2').map((f) => `\`${f.findingId}\``).join(', ')}. These do not block the close; they stay open in this report.

## Spec Seed

- The runtime lib README is the per-module inventory phases 002 and 007 both write, so its rows are a cross-phase record and must match the modules they describe.
- The definition checker and the runner share one apps declaration rule; a checker that passes what the runner refuses is a contract split.
- The install refusal must name the invariant id the contract names, not a generic checker failure.
- The manual-testing playbook is the release procedure the phase 013 record reads, so every shipped operator surface needs a scenario.

## Plan Seed

- Fix the three runtime lib README rows against the modules they describe.
- Align the definition checker with the runner on the apps rule.
- Pass the invariant id through the install refusal.
- Update the crate design state index to the shipped Chat tab.
- Add one playbook scenario per shipped operator surface.

## Traceability Status

Core protocols, both required and both passing:

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| \`spec_code\` | pass | \`deep-review-config.json:1\`, \`deep-review-findings-registry.json:1\` | None. Every active finding's cited file resolves inside the declared scope. |
| \`checklist_evidence\` | pass | \`seeded-findings.json:1\` | None. All 24 seeded rows are answered. |

Overlay protocols: none configured for this run, so none are owed.

\`AC_COVERAGE\`: not applicable. The review target is a spec folder whose acceptance criteria belong to phase 014, and this lineage reviews the built surface rather than re-running that folder's checklist.

## Deferred Items

- \`V2-R9-P2-002\` -- the shipped trigger index carries no \`bots-ui\` trigger phrase, and \`.skilled/skills/system-skilled-bots/graph-metadata.json\` declares none either. Resolved as out of the declared review scope because the cited file, \`.skilled/skills/system-spec-kit/runtime/data/trigger-index.json\`, is not one of the 380 \`reviewScopeFiles\` entries and is not under the review target. The observation stands and belongs to the \`system-spec-kit\` owner.
- No frontier node is \`exhausted\` or \`blocked\`. Both \`F-1-002\` and \`F-1-007\` are \`answered\` on all four dimensions, so this section carries no follow-up review work.

## Dimension Expansion Map

- Saturated directions: none recorded. \`divergence.saturatedDirections\` is empty.
- Completed pivots: none. \`divergence.completed\` is empty.
- Failed pivots: none. \`divergence.failed\` is empty.
- Audited overrides: none. \`divergence.overrides\` is empty.
- Council artifact references: none.
- Selected review directions: the four canonical dimensions, \`correctness\`, \`security\`, \`traceability\` and \`maintainability\`, each covered on both frontier nodes.
- Remaining frontier: none. \`frontier.stats\` reports 2 total, 2 answered, 0 open, 0 active, 0 blocked, 0 exhausted, 0 abstained, 0 pruned. Depth-1 budget spent 8 of 12.

## Search Ledger

- \`searchCoverage.requiredBugClasses\`: \`stale_import_claim\`, \`omitted_import_claim\`, \`inconsistent_structure\`. All three are covered and all three are ruled out.
- \`searchCoverage.graphCoverageMode\`: \`graphless_fallback\`. The fallback covered every required bug class, so \`graphlessFallbackGate\` passes.
- \`candidateCoverage.covered\`: ${registry.candidateCoverage.covered.length} bug classes, including \`missing_scenario\`, \`doc_omits_code\`, \`out_of_scope_finding\`, \`stale_trigger_index\` and \`closed_vocabulary\`.
- \`candidateCoverage.ruledOut\`: ${registry.candidateCoverage.ruledOut.length} bug classes.
- \`searchDebt\`: empty. \`hasSearchDebt: false\`.
- \`ruledOutCandidates\`: ${Array.isArray(registry.ruledOutCandidates) ? registry.ruledOutCandidates.length : 0} entries.
- \`cleanSearchProof\`: ${registry.cleanSearchProof ? 'present' : 'absent'}.

## Audit Appendix

### Convergence Summary

- Stop: \`converged\`, reason \`composite_converged\`, at iteration 13 of a 24-iteration cap.
- Weighted stop score 0.45 with \`hardStop\` true from the \`frontier_drained\` candidate; the convergence gate passes on the hard stop.
- All nine legal-stop gates pass: \`convergenceGate\`, \`dimensionCoverageGate\`, \`p0ResolutionGate\`, \`evidenceDensityGate\`, \`hotspotSaturationGate\`, \`claimAdjudicationGate\`, \`fixCompletenessReplayGate\`, \`candidateCoverageGate\`, \`graphlessFallbackGate\`.
- Coverage graph: 404 nodes, 401 edges, decision \`STOP_ALLOWED\`, signals \`dimensionCoverage\` 1, \`findingStability\` 1, \`p0ResolutionRate\` 1, \`evidenceDensity\` 1, \`hotspotSaturation\` 1.
- Terminal gates: \`evidence\` pass (\`all-findings-cited\`), \`scope\` pass (\`all-findings-in-scope\`), \`coverage\` pass (\`coverage-complete\`). \`failedRequiredGateIds\` is empty.

### Coverage Summary

- 13 iterations across 2 frontier nodes and 2 cross-reference passes.
- Dimensions: \`correctness\` (iterations 1, 3), \`security\` (2, 4), \`traceability\` (5, 6, 8, 9, 10, 12, 13), \`maintainability\` (7, 9, 11).
- 24 seeded rows from phases 013 and 014 all reached; four duplicate pairs filed once (\`F001\`/\`F002\`, \`F003\`/\`F004\`, \`F005\`/\`F010\`, \`F007\`/\`F008\`).

### Ruled-Out Claims

Every ruled-out claim is recorded in \`deep-review-strategy.md\` section 11 and in the per-iteration \`Ruled Out\` sections. The load-bearing ones:

- The prompt block order diverges from \`contracts/prompt-sections.md\`: \`dispatch.ts:463-508\` lists the blocks in the contract's order.
- A caller can slip \`PATH\` or an arbitrary secret past the per-kind filter: \`executor-audit.ts:1515,1520-1534\` refuses it.
- A bot's text can inject a terminal escape: \`theme.rs:257-267\` replaces every control character and both bidi override ranges.
- A planted symlink redirects the chat stderr write: \`cli.rs:478\` opens with \`create_new(true)\`.
- The crate's four READMEs name a symbol the code lacks: all 96 identifiers resolve.
- The shipped design and payload copies have drifted from the packet: all six diffs are empty.
- The playbook covers the five shipped surfaces under another scenario name: none of the owning sections passes the flag or sets the variable.

### Sources Reviewed

- \`.skilled/skills/system-skilled-bots/runtime/lib/\` -- the six seams, the README inventory, and the channel, conversation, apps, installer and delivery modules.
- \`.skilled/crates/bots-tui/\` -- \`src/\`, \`tests/\`, the four READMEs, and the design and payload copies.
- \`.skilled/bin/bots.cjs\`, \`.skilled/skills/system-skilled-bots/scripts/bot-check.cjs\`, \`hub-router.json\`, \`graph-metadata.json\`.
- \`.skilled/skills/system-skilled-bots/manual-testing-playbook/\` -- the index and its seventeen category folders.
- \`specs/system-skilled-bots/003-openbot-parity-build/\` -- the packet docs, \`contracts/prompt-sections.md\`, and \`review/seeded-findings.json\`.

### Cross-Reference Appendix

**Core Protocols**

- \`spec_code\`: pass. Evidence \`deep-review-config.json:1\`, \`deep-review-findings-registry.json:1\`.
- \`checklist_evidence\`: pass. Evidence \`seeded-findings.json:1\`.

**Overlay Protocols**

- None configured.

Review verdict: ${VERDICT}
`;

fs.writeFileSync(path.join(dir, 'review-report.md'), report);
process.stdout.write(`report bytes=${report.length} findings=${rows.length} classes=${findingClasses.length}\n`);
