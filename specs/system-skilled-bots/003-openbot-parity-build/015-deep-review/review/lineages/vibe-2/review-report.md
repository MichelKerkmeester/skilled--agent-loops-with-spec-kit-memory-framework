# Deep Review Report -- phase 015, lineage `vibe-2`

## Executive Summary

- Overall verdict: CONDITIONAL
- hasAdvisories: false
- P0/P1/P2 counts: 0 / 7 / 10. These are the counts the verdict used, read from `deep-review-findings-registry.json` after the last reducer pass.
- Self-check outcomes: no finding was downgraded or called a false positive in this lineage. Two findings were resolved rather than refuted: `V2-R9-P1-001` was superseded by `V2-R12-P1-001` because it carried no `file:line`, and `V2-R9-P2-002` was resolved as out of the declared review scope. Both resolutions are recorded in the iteration artifacts and the delta files.
- Review scope summary: 380 `reviewScopeFiles` entries under `specs/system-skilled-bots/003-openbot-parity-build`, `.skilled/bin/`, `.skilled/crates/bots-tui/` and `.skilled/skills/system-skilled-bots/`, reviewed across the four canonical dimensions over 13 iterations. Two frontier nodes, `F-1-002` (runtime seams) and `F-1-007` (the `bots-tui` crate), were answered on all four dimensions.
- Operator review focus: Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it. The review target is read-only: never edit a file outside your own lineage folder. Report every finding with path:line.
- Stop: `converged` at iteration 13 of 24, reason `composite_converged`, with all nine legal-stop gates passing and the coverage graph reporting `STOP_ALLOWED`.

## Planning Trigger

`/speckit:plan` is required. The review carries 7 active P1 findings and no active P0, so the verdict is CONDITIONAL and the fix pass is the next step.

```json
{
  "triggered": true,
  "verdict": "CONDITIONAL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "V2-R1-P1-001",
      "severity": "P1",
      "title": "The delivery.ts row states one channel where the module declares five",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/README.md:74",
      "findingClass": "docs-truth"
    },
    {
      "id": "V2-R1-P1-002",
      "severity": "P1",
      "title": "The runner.ts row drops two steps from the fixed order it claims to state",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/README.md:73",
      "findingClass": "docs-truth"
    },
    {
      "id": "V2-R1-P1-003",
      "severity": "P1",
      "title": "The FILES table omits three modules, apps.ts among them",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/README.md:87",
      "findingClass": "docs-truth"
    },
    {
      "id": "V2-R12-P1-001",
      "severity": "P1",
      "title": "The playbook's 58 scenarios never exercise five shipped operator surfaces",
      "dimension": "traceability",
      "location": ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26",
      "findingClass": "UNKNOWN"
    },
    {
      "id": "V2-R2-P1-001",
      "severity": "P1",
      "title": "The checker passes an apps declaration the runner will refuse",
      "dimension": "security",
      "location": ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265",
      "findingClass": "cross-phase-consistency"
    },
    {
      "id": "V2-R5-P1-001",
      "severity": "P1",
      "title": "The design state index still documents the Chat tab as a phase 010 placeholder",
      "dimension": "traceability",
      "location": ".skilled/crates/bots-tui/design/mockups.md:50",
      "findingClass": "traceability"
    },
    {
      "id": "V2-R8-P1-001",
      "severity": "P1",
      "title": "The install refusal names checker-failed where the contract names the invariant",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595",
      "findingClass": "traceability"
    },
    {
      "id": "V2-R1-P2-001",
      "severity": "P2",
      "title": "The stale module count in the overview",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/README.md:15",
      "findingClass": "docs-truth"
    },
    {
      "id": "V2-R1-P2-002",
      "severity": "P2",
      "title": "The chat pre-check measures a prompt without the blocks the real dispatch adds",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581",
      "findingClass": "correctness"
    },
    {
      "id": "V2-R2-P2-001",
      "severity": "P2",
      "title": "A restored tree config loses the mode it had",
      "dimension": "security",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84",
      "findingClass": "security"
    },
    {
      "id": "V2-R3-P2-001",
      "severity": "P2",
      "title": "A read cancelled at quit is classified as a timeout",
      "dimension": "correctness",
      "location": ".skilled/crates/bots-tui/src/cli.rs:277",
      "findingClass": "correctness"
    },
    {
      "id": "V2-R4-P2-001",
      "severity": "P2",
      "title": "A chat send's stderr file is world-readable in the shared temp directory",
      "dimension": "security",
      "location": ".skilled/crates/bots-tui/src/cli.rs:476",
      "findingClass": "security"
    },
    {
      "id": "V2-R5-P2-001",
      "severity": "P2",
      "title": "A state-root-relative path in the runtime README is read as a repository path",
      "dimension": "traceability",
      "location": ".skilled/skills/system-skilled-bots/runtime/lib/README.md:84",
      "findingClass": "traceability"
    },
    {
      "id": "V2-R6-P2-001",
      "severity": "P2",
      "title": "The FLAGS section lists two of the five flags the binary parses",
      "dimension": "traceability",
      "location": ".skilled/crates/bots-tui/README.md:105",
      "findingClass": "traceability"
    },
    {
      "id": "V2-R7-P2-001",
      "severity": "P2",
      "title": "Neither crate root declares the safety attribute the style guide requires",
      "dimension": "maintainability",
      "location": ".skilled/crates/bots-tui/src/lib.rs:1",
      "findingClass": "maintainability"
    },
    {
      "id": "V2-R9-P2-001",
      "severity": "P2",
      "title": "The hub pins the literal word order run the bot <id>",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/hub-router.json:59",
      "findingClass": "maintainability"
    },
    {
      "id": "V2-R9-P2-003",
      "severity": "P2",
      "title": "The hub's stage-one vocabulary is a closed list of exact phrases",
      "dimension": "correctness",
      "location": ".skilled/skills/system-skilled-bots/graph-metadata.json:44",
      "findingClass": "maintainability"
    }
  ],
  "remediationWorkstreams": [
    {
      "id": "WS-1",
      "severity": "P1",
      "order": 1,
      "scope": "runtime lib README truth",
      "findingIds": [
        "V2-R1-P1-001",
        "V2-R1-P1-002",
        "V2-R1-P1-003"
      ]
    },
    {
      "id": "WS-2",
      "severity": "P1",
      "order": 2,
      "scope": "checker and runner agreement",
      "findingIds": [
        "V2-R2-P1-001"
      ]
    },
    {
      "id": "WS-3",
      "severity": "P1",
      "order": 3,
      "scope": "install refusal reason",
      "findingIds": [
        "V2-R8-P1-001"
      ]
    },
    {
      "id": "WS-4",
      "severity": "P1",
      "order": 4,
      "scope": "crate design record",
      "findingIds": [
        "V2-R5-P1-001"
      ]
    },
    {
      "id": "WS-5",
      "severity": "P1",
      "order": 5,
      "scope": "manual-testing playbook coverage",
      "findingIds": [
        "V2-R12-P1-001"
      ]
    },
    {
      "id": "WS-6",
      "severity": "P2",
      "order": 6,
      "scope": "advisories",
      "findingIds": [
        "V2-R1-P2-001",
        "V2-R1-P2-002",
        "V2-R2-P2-001",
        "V2-R3-P2-001",
        "V2-R4-P2-001",
        "V2-R5-P2-001",
        "V2-R6-P2-001",
        "V2-R7-P2-001",
        "V2-R9-P2-001",
        "V2-R9-P2-003"
      ]
    }
  ],
  "specSeed": [
    "The runtime lib README is the per-module inventory phases 002 and 007 both write; its rows must match the modules they describe.",
    "The definition checker and the runner must agree on the apps declaration rule.",
    "The install refusal must name the invariant id the contract names.",
    "The manual-testing playbook is the release procedure, so every shipped operator surface needs a scenario."
  ],
  "planSeed": [
    "Fix the three runtime lib README rows against the modules they describe.",
    "Align the definition checker with the runner on the apps rule.",
    "Pass the invariant id through the install refusal.",
    "Update the crate design state index to the shipped Chat tab.",
    "Add one playbook scenario per shipped operator surface."
  ],
  "findingClasses": [
    "UNKNOWN",
    "correctness",
    "cross-phase-consistency",
    "docs-truth",
    "maintainability",
    "security",
    "traceability"
  ],
  "affectedSurfacesSeed": [
    ".skilled/crates/bots-tui/README.md:105",
    ".skilled/crates/bots-tui/design/mockups.md:50",
    ".skilled/crates/bots-tui/src/cli.rs:277",
    ".skilled/crates/bots-tui/src/cli.rs:476",
    ".skilled/crates/bots-tui/src/lib.rs:1",
    ".skilled/skills/system-skilled-bots/graph-metadata.json:44",
    ".skilled/skills/system-skilled-bots/hub-router.json:59",
    ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md:15",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md:73",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md:74",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md:84",
    ".skilled/skills/system-skilled-bots/runtime/lib/README.md:87",
    ".skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84",
    ".skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581",
    ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595",
    ".skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265"
  ],
  "fixCompletenessRequired": true
}
```

## Active Finding Registry

0 active P0, 7 active P1, 10 active P2. Every row below is read from `deep-review-findings-registry.json`.

### V2-R1-P1-001 -- P1 -- The delivery.ts row states one channel where the module declares five

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74`
- Impact: An operator reading the delivery row plans for one channel and ships five; the row is the only per-module inventory the runtime has.
- Fix recommendation: Rewrite the delivery.ts row to name all five channels the module declares.
- Disposition: active
- Finding class: docs-truth
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R1-P1-002 -- P1 -- The runner.ts row drops two steps from the fixed order it claims to state

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:73`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:73`
- Impact: The row claims to state the fixed step order and drops two steps, so a follow-on change can reorder the runner against a doc that looks authoritative.
- Fix recommendation: Restore the two missing steps in the runner.ts row so it matches the module.
- Disposition: active
- Finding class: docs-truth
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R1-P1-003 -- P1 -- The FILES table omits three modules, apps.ts among them

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:87`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:87`
- Impact: Three modules, apps.ts among them, are absent from the FILES table, so a reader cannot find them from the inventory.
- Fix recommendation: Add the three missing rows to the FILES table.
- Disposition: active
- Finding class: docs-truth
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R12-P1-001 -- P1 -- The playbook's 58 scenarios never exercise five shipped operator surfaces

- Dimension: traceability
- Location: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26`
- Evidence: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:26`
- Impact: Five shipped operator surfaces have no manual scenario, so a regression in any of them reaches release with no documented check to catch it.
- Fix recommendation: Add one scenario per surface to the playbook, or record a decision that the corpus is a sample rather than the release procedure.
- Disposition: active
- Finding class: UNKNOWN
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R2-P1-001 -- P1 -- The checker passes an apps declaration the runner will refuse

- Dimension: security
- Location: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265`
- Evidence: `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs:265`
- Impact: The definition checker passes an apps declaration the runner then refuses, so a bot that validates clean fails at dispatch.
- Fix recommendation: Make the checker apply the runner's apps rule, or make the runner accept what the checker passes.
- Disposition: active
- Finding class: cross-phase-consistency
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R5-P1-001 -- P1 -- The design state index still documents the Chat tab as a phase 010 placeholder

- Dimension: traceability
- Location: `.skilled/crates/bots-tui/design/mockups.md:50`
- Evidence: `.skilled/crates/bots-tui/design/mockups.md:50`
- Impact: The design state index still documents the Chat tab as a phase 010 placeholder, so the design record contradicts the shipped screen.
- Fix recommendation: Update the state index row to the shipped Chat tab.
- Disposition: active
- Finding class: traceability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R8-P1-001 -- P1 -- The install refusal names checker-failed where the contract names the invariant

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:595`
- Impact: The install refusal prints checker-failed where the contract names routine-floor-15-minutes, so an operator cannot map the refusal to the invariant.
- Fix recommendation: Pass the invariant id through to the refusal message.
- Disposition: active
- Finding class: traceability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R1-P2-001 -- P2 -- The stale module count in the overview

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`
- Impact: The overview states a stale module count.
- Fix recommendation: Update the count.
- Disposition: active
- Finding class: docs-truth
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R1-P2-002 -- P2 -- The chat pre-check measures a prompt without the blocks the real dispatch adds

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:581`
- Impact: The chat pre-check measures a prompt without the blocks the real dispatch adds, so the bound is checked against the wrong length.
- Fix recommendation: Measure the composed prompt.
- Disposition: active
- Finding class: correctness
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R2-P2-001 -- P2 -- A restored tree config loses the mode it had

- Dimension: security
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts:84`
- Impact: A restored tree config loses the mode it had.
- Fix recommendation: Carry the mode through the restore path.
- Disposition: active
- Finding class: security
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R3-P2-001 -- P2 -- A read cancelled at quit is classified as a timeout

- Dimension: correctness
- Location: `.skilled/crates/bots-tui/src/cli.rs:277`
- Evidence: `.skilled/crates/bots-tui/src/cli.rs:277`
- Impact: A read cancelled at quit is classified as a timeout.
- Fix recommendation: Map Stop::Cancel to its own fail kind.
- Disposition: active
- Finding class: correctness
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R4-P2-001 -- P2 -- A chat send's stderr file is world-readable in the shared temp directory

- Dimension: security
- Location: `.skilled/crates/bots-tui/src/cli.rs:476`
- Evidence: `.skilled/crates/bots-tui/src/cli.rs:476`
- Impact: A chat send's stderr file is world-readable in the shared temp directory.
- Fix recommendation: Create the file with mode 0o600.
- Disposition: active
- Finding class: security
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R5-P2-001 -- P2 -- A state-root-relative path in the runtime README is read as a repository path

- Dimension: traceability
- Location: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:84`
- Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/README.md:84`
- Impact: A state-root-relative path in the runtime README is read as a repository path.
- Fix recommendation: Mark the path as state-root-relative.
- Disposition: active
- Finding class: traceability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R6-P2-001 -- P2 -- The FLAGS section lists two of the five flags the binary parses

- Dimension: traceability
- Location: `.skilled/crates/bots-tui/README.md:105`
- Evidence: `.skilled/crates/bots-tui/README.md:105`
- Impact: The FLAGS section lists two of the five flags the binary parses.
- Fix recommendation: List all five flags.
- Disposition: active
- Finding class: traceability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R7-P2-001 -- P2 -- Neither crate root declares the safety attribute the style guide requires

- Dimension: maintainability
- Location: `.skilled/crates/bots-tui/src/lib.rs:1`
- Evidence: `.skilled/crates/bots-tui/src/lib.rs:1`
- Impact: Neither crate root declares the safety attribute the style guide requires.
- Fix recommendation: Add #![deny(unsafe_op_in_unsafe_fn)] to both crate roots.
- Disposition: active
- Finding class: maintainability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R9-P2-001 -- P2 -- The hub pins the literal word order run the bot <id>

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/hub-router.json:59`
- Evidence: `.skilled/skills/system-skilled-bots/hub-router.json:59`
- Impact: The hub pins the literal word order run the bot <id>.
- Fix recommendation: Widen the phrase to the intent rather than the word order.
- Disposition: active
- Finding class: maintainability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

### V2-R9-P2-003 -- P2 -- The hub's stage-one vocabulary is a closed list of exact phrases

- Dimension: correctness
- Location: `.skilled/skills/system-skilled-bots/graph-metadata.json:44`
- Evidence: `.skilled/skills/system-skilled-bots/graph-metadata.json:44`
- Impact: The hub's stage-one vocabulary is a closed list of exact phrases.
- Fix recommendation: Open the vocabulary or record the closure as a decision.
- Disposition: active
- Finding class: maintainability
- Scope proof: UNKNOWN
- Affected surface hints: UNKNOWN

## Remediation Workstreams

1. **WS-1 -- runtime lib README truth (P1).** `V2-R1-P1-001`, `V2-R1-P1-002`, `V2-R1-P1-003`. Three rows of the per-module inventory disagree with the modules they describe. One edit to `runtime/lib/README.md` closes all three.
2. **WS-2 -- checker and runner agreement (P1).** `V2-R2-P1-001`. The definition checker passes an apps declaration the runner refuses. Fix one side or the other, not both.
3. **WS-3 -- install refusal reason (P1).** `V2-R8-P1-001`. The refusal prints `checker-failed` where the contract names `routine-floor-15-minutes`.
4. **WS-4 -- crate design record (P1).** `V2-R5-P1-001`. The design state index still documents the Chat tab as a placeholder.
5. **WS-5 -- playbook coverage (P1).** `V2-R12-P1-001`. Five shipped operator surfaces have no scenario.
6. **P2 advisories, not blocking.** `V2-R1-P2-001`, `V2-R1-P2-002`, `V2-R2-P2-001`, `V2-R3-P2-001`, `V2-R4-P2-001`, `V2-R5-P2-001`, `V2-R6-P2-001`, `V2-R7-P2-001`, `V2-R9-P2-001`, `V2-R9-P2-003`. These do not block the close; they stay open in this report.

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
| `spec_code` | pass | `deep-review-config.json:1`, `deep-review-findings-registry.json:1` | None. Every active finding's cited file resolves inside the declared scope. |
| `checklist_evidence` | pass | `seeded-findings.json:1` | None. All 24 seeded rows are answered. |

Overlay protocols: none configured for this run, so none are owed.

`AC_COVERAGE`: not applicable. The review target is a spec folder whose acceptance criteria belong to phase 014, and this lineage reviews the built surface rather than re-running that folder's checklist.

## Deferred Items

- `V2-R9-P2-002` -- the shipped trigger index carries no `bots-ui` trigger phrase, and `.skilled/skills/system-skilled-bots/graph-metadata.json` declares none either. Resolved as out of the declared review scope because the cited file, `.skilled/skills/system-spec-kit/runtime/data/trigger-index.json`, is not one of the 380 `reviewScopeFiles` entries and is not under the review target. The observation stands and belongs to the `system-spec-kit` owner.
- No frontier node is `exhausted` or `blocked`. Both `F-1-002` and `F-1-007` are `answered` on all four dimensions, so this section carries no follow-up review work.

## Dimension Expansion Map

- Saturated directions: none recorded. `divergence.saturatedDirections` is empty.
- Completed pivots: none. `divergence.completed` is empty.
- Failed pivots: none. `divergence.failed` is empty.
- Audited overrides: none. `divergence.overrides` is empty.
- Council artifact references: none.
- Selected review directions: the four canonical dimensions, `correctness`, `security`, `traceability` and `maintainability`, each covered on both frontier nodes.
- Remaining frontier: none. `frontier.stats` reports 2 total, 2 answered, 0 open, 0 active, 0 blocked, 0 exhausted, 0 abstained, 0 pruned. Depth-1 budget spent 8 of 12.

## Search Ledger

- `searchCoverage.requiredBugClasses`: `stale_import_claim`, `omitted_import_claim`, `inconsistent_structure`. All three are covered and all three are ruled out.
- `searchCoverage.graphCoverageMode`: `graphless_fallback`. The fallback covered every required bug class, so `graphlessFallbackGate` passes.
- `candidateCoverage.covered`: 38 bug classes, including `missing_scenario`, `doc_omits_code`, `out_of_scope_finding`, `stale_trigger_index` and `closed_vocabulary`.
- `candidateCoverage.ruledOut`: 26 bug classes.
- `searchDebt`: empty. `hasSearchDebt: false`.
- `ruledOutCandidates`: 31 entries.
- `cleanSearchProof`: present.

## Audit Appendix

### Convergence Summary

- Stop: `converged`, reason `composite_converged`, at iteration 13 of a 24-iteration cap.
- Weighted stop score 0.45 with `hardStop` true from the `frontier_drained` candidate; the convergence gate passes on the hard stop.
- All nine legal-stop gates pass: `convergenceGate`, `dimensionCoverageGate`, `p0ResolutionGate`, `evidenceDensityGate`, `hotspotSaturationGate`, `claimAdjudicationGate`, `fixCompletenessReplayGate`, `candidateCoverageGate`, `graphlessFallbackGate`.
- Coverage graph: 404 nodes, 401 edges, decision `STOP_ALLOWED`, signals `dimensionCoverage` 1, `findingStability` 1, `p0ResolutionRate` 1, `evidenceDensity` 1, `hotspotSaturation` 1.
- Terminal gates: `evidence` pass (`all-findings-cited`), `scope` pass (`all-findings-in-scope`), `coverage` pass (`coverage-complete`). `failedRequiredGateIds` is empty.

### Coverage Summary

- 13 iterations across 2 frontier nodes and 2 cross-reference passes.
- Dimensions: `correctness` (iterations 1, 3), `security` (2, 4), `traceability` (5, 6, 8, 9, 10, 12, 13), `maintainability` (7, 9, 11).
- 24 seeded rows from phases 013 and 014 all reached; four duplicate pairs filed once (`F001`/`F002`, `F003`/`F004`, `F005`/`F010`, `F007`/`F008`).

### Ruled-Out Claims

Every ruled-out claim is recorded in `deep-review-strategy.md` section 11 and in the per-iteration `Ruled Out` sections. The load-bearing ones:

- The prompt block order diverges from `contracts/prompt-sections.md`: `dispatch.ts:463-508` lists the blocks in the contract's order.
- A caller can slip `PATH` or an arbitrary secret past the per-kind filter: `executor-audit.ts:1515,1520-1534` refuses it.
- A bot's text can inject a terminal escape: `theme.rs:257-267` replaces every control character and both bidi override ranges.
- A planted symlink redirects the chat stderr write: `cli.rs:478` opens with `create_new(true)`.
- The crate's four READMEs name a symbol the code lacks: all 96 identifiers resolve.
- The shipped design and payload copies have drifted from the packet: all six diffs are empty.
- The playbook covers the five shipped surfaces under another scenario name: none of the owning sections passes the flag or sets the variable.

### Sources Reviewed

- `.skilled/skills/system-skilled-bots/runtime/lib/` -- the six seams, the README inventory, and the channel, conversation, apps, installer and delivery modules.
- `.skilled/crates/bots-tui/` -- `src/`, `tests/`, the four READMEs, and the design and payload copies.
- `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`, `hub-router.json`, `graph-metadata.json`.
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/` -- the index and its seventeen category folders.
- `specs/system-skilled-bots/003-openbot-parity-build/` -- the packet docs, `contracts/prompt-sections.md`, and `review/seeded-findings.json`.

### Cross-Reference Appendix

**Core Protocols**

- `spec_code`: pass. Evidence `deep-review-config.json:1`, `deep-review-findings-registry.json:1`.
- `checklist_evidence`: pass. Evidence `seeded-findings.json:1`.

**Overlay Protocols**

- None configured.

Review verdict: CONDITIONAL
