# Deep Review Synthesis

## 1. Executive Summary

- **Verdict:** FAIL
- **hasAdvisories:** false. Active P2 findings remain, but the verdict is FAIL rather than PASS.
- **Counts used by the verdict:** P0=0, P1=0, P2=2.
- **Stop reason:** `maxIterationsReached` after 2 iterations.
- **Release readiness:** `in-progress`; required review coverage is incomplete.
- **Terminal gates:** evidence PASS (`all-findings-cited`); scope PASS (`all-findings-in-scope`); coverage FAIL (`missing-dimensions`). The `traceability` and `maintainability` dimensions remain unreviewed (2 of 4 dimensions covered, 0.50).
- **Self-check:** No active P0 or P1 findings required a synthesis adversarial review. The per-iteration claim-adjudication gate passed with no missing packets.
- **Scope:** The 21-file dispatcher-bound scope covers the `/bots:create`, `/bots:run`, `/bots:schedule`, `/bots:status`, and `/doctor:bots` command docs, workflow YAML, presentation text, and command metadata. CLI, runtime, checker, and mode packets were read as comparators only.
- **Operator review focus:** Mismatches between the bots slash commands (command docs, auto/confirm YAML, presentation text, command-metadata.json) and the real bots CLI (.skilled/bin/bots.cjs, runtime/), the /doctor:bots checker and the owning mode packets. Check each command line a step would run: verb, subcommand, flags, argument order, ids (listen:<channel>, daemon:signal, tunnel:whatsapp, intake:<provider>, drain), exit codes, parsed refusal lines, script paths. Check auto and confirm YAML agree, presentation matches the workflow, argument-hint and description match command-metadata.json and the CLI, read-only commands run no mutating verb, and confirm-mode gates exist. Report only mismatches tied to a command file and line plus the contradicting code or mode-packet line. No style preferences.

## 2. Planning Trigger

`/speckit:plan` is required because the review verdict is FAIL: a required coverage gate failed, and the `spec_code` core traceability protocol also failed. The plan should first complete the unreviewed dimensions, then address the two active P2 command-contract mismatches.

**Planning Packet**

```json
{
  "triggered": true,
  "reviewDidNotRun": false,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "LUNA-R1-P2-001",
      "severity": "P2",
      "title": "Channel setup is missing from the /bots:run workflow input contract",
      "dimension": "correctness",
      "file": ".skilled/commands/bots/assets/bots-run-auto.yaml:38",
      "findingClass": "correctness",
      "scopeProof": "The mismatching workflow and presentation lines are in the pre-bound target; the router, CLI and mode packet are read-only comparators.",
      "affectedSurfaceHints": [
        "/bots:run channel setup",
        "channel first-run onboarding",
        "auto/confirm input parity"
      ]
    },
    {
      "id": "LUNA-R2-P2-001",
      "severity": "P2",
      "title": "The status argument hint overstates where --all is accepted",
      "dimension": "security",
      "file": ".skilled/commands/bots/status.md:3",
      "findingClass": "correctness",
      "scopeProof": "The argument hint and metadata are in the pre-bound command-file target; the status CLI parser and owning mode packet are read-only comparators.",
      "affectedSurfaceHints": [
        "/bots:status argument-hint",
        "command-metadata.json /bots:status entry",
        "activity and routines flags"
      ]
    }
  ],
  "remediationWorkstreams": [
    {
      "priority": "required-gate",
      "title": "Complete review coverage",
      "actions": [
        "Review the traceability and maintainability dimensions across the declared 21-file command scope.",
        "Reconcile the iteration-2 search ledger into the reducer-owned search coverage summary before reassessing the terminal gate."
      ]
    },
    {
      "priority": "P2",
      "title": "Clarify /bots:run channel setup inputs",
      "actions": [
        "Add setup to the channel_args contract and presentation input list, or document the generic pass-through behavior explicitly."
      ]
    },
    {
      "priority": "P2",
      "title": "Constrain /bots:status --all hints",
      "actions": [
        "Limit the argument hint and command metadata to --all for status and inbox, or show view-specific flag forms."
      ]
    }
  ],
  "specSeed": [
    "Document the supported /bots:run channel setup subverb in the workflow input contract and presentation text, or state how the generic channel_args pass-through carries it.",
    "Document that /bots:status accepts --all for status and inbox views only; activity and routines accept --json only.",
    "Record traceability and maintainability evidence for the full dispatcher-bound command scope before closing the review."
  ],
  "planSeed": [
    "Continue the deep review over traceability and maintainability and resolve the failed coverage gate.",
    "Align /bots:run auto/confirm inputs and presentation with the supported channel setup command.",
    "Align /bots:status frontmatter and command-metadata.json flag hints with the CLI and status mode contract.",
    "Reconcile reducer-owned candidate coverage and search debt with the iteration-2 search ledger, then rerun terminal gates."
  ],
  "findingClasses": ["correctness"],
  "affectedSurfacesSeed": [
    "/bots:run channel setup",
    "channel first-run onboarding",
    "auto/confirm input parity",
    "/bots:status argument-hint",
    "command-metadata.json /bots:status entry",
    "activity and routines flags"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

<!-- MACHINE-OWNED: START -->

| ID | Severity | Title | Dimension | In-scope evidence | Impact | Recommendation | Disposition | Finding class | Scope proof | Affected surfaces |
|----|----------|-------|-----------|-------------------|--------|----------------|-------------|---------------|------------|-------------------|
| LUNA-R1-P2-001 | P2 | Channel setup is missing from the `/bots:run` workflow input contract | correctness | `.skilled/commands/bots/assets/bots-run-auto.yaml:38`; `.skilled/commands/bots/assets/bots-run-confirm.yaml:40`; `.skilled/commands/bots/assets/bots-run-presentation.txt:22`; comparator: `.skilled/bin/bots.cjs:506,521` and `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:32` | A supported setup subverb is absent from the guided input list, leaving its route less discoverable and potentially unresolved by the workflow. | Include `setup` in the `channel_args` contract and presentation, or define the list as illustrative and document pass-through. | active | correctness | Workflow and presentation lines are in the pre-bound target; CLI and mode packet are comparators only. | `/bots:run` channel setup; first-run channel onboarding; auto/confirm input parity |
| LUNA-R2-P2-001 | P2 | The status argument hint overstates where `--all` is accepted | security | `.skilled/commands/bots/status.md:3`; `.skilled/skills/system-skilled-bots/command-metadata.json:156`; comparator: `.skilled/bin/bots.cjs:255-257` and `.skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:52` | The hint suggests `--all` works with every view, but the CLI refuses it for `activity` and `routines`. | Limit the hint and metadata to `--all` for `status` and `inbox`, or show each view's supported flags. | active | correctness | The hint and metadata are in the pre-bound target; CLI and mode packet are comparators only. | `/bots:status` hint; metadata entry; activity and routines flags |

<!-- MACHINE-OWNED: END -->

## 4. Remediation Workstreams

1. **Required gate — complete review coverage.** Review `traceability` and `maintainability` across the remaining command-scope evidence. Reconcile the iteration-2 search ledger with reducer-owned coverage before recording new terminal gates.
2. **P2 advisory — `/bots:run` setup contract.** Align auto, confirm, and presentation inputs with the supported `channel setup` command.
3. **P2 advisory — `/bots:status` flag hint.** Align `status.md` and `command-metadata.json` with the CLI's view-specific `--all` support.

## 5. Spec Seed

- Specify the supported channel setup input in `/bots:run`, keeping auto and confirm contracts and the presentation aligned.
- Specify `/bots:status` flag support per view: `status` and `inbox` accept `--all`; `activity` and `routines` accept `--json` only.
- Complete and record traceability and maintainability coverage for the full declared command scope.

## 6. Plan Seed

- Run a follow-on `/deep:review` pass for `traceability` and `maintainability`; collect command-line evidence against the CLI, checker, metadata, and mode packets.
- Update the `/bots:run` input list and presentation to include setup or clarify generic argument pass-through.
- Update `/bots:status` frontmatter and the metadata entry so the advertised `--all` combinations match the CLI and mode contract.
- Reconcile the iteration-2 search ledger with reducer-owned search coverage, then rerun terminal gates and derive the verdict again.

## 7. Traceability Status

### Core protocols

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| `spec_code` | FAIL (hard) | Iteration 1: `.skilled/commands/bots/assets/bots-run-auto.yaml:38`, `.skilled/commands/bots/run.md:15`, `.skilled/bin/bots.cjs:506`, channel mode packet `messaging-channels.md:32`. Iteration 2: `.skilled/commands/bots/status.md:3`, `command-metadata.json:156`, `.skilled/bin/bots.cjs:255-257`, status mode `SKILL.md:52`. | The run setup input is omitted; the status hint and metadata overstate `--all` support. |
| `checklist_evidence` | notApplicable | The pre-bound scope is command docs, workflow/presentation assets, and metadata; it contains no acceptance checklist (`review-scope-files.txt:1`). | None for this file-target review. |

### Overlay protocols

| Protocol | Status | Evidence | Unresolved drift |
|----------|--------|----------|------------------|
| `skill_agent` | notApplicable | No bot agent definition is in the pre-bound target. | None in declared scope. |
| `agent_cross_runtime` | notApplicable | Runtime mirrors are outside the pre-bound command-file target. | None in declared scope. |
| `feature_catalog_code` | notApplicable | No feature catalog is in the pre-bound target. | None in declared scope. |
| `playbook_capability` | notApplicable | The manual testing playbook is outside the pre-bound target. | None in declared scope. |

`AC_COVERAGE`: not applicable; the review target is a set of command files, not a lifecycle-active spec-folder target. The separate terminal coverage gate failed because two configured review dimensions were not examined.

The resource map was emitted during synthesis. `resource_map_present` is false, so the optional Resource Map Coverage Gate was not evaluated.

## 8. Deferred Items

- **Required review work:** `traceability` and `maintainability` were not covered before the configured two-iteration cap.
- **Search debt:** reducer state retains `SL-006` (`remaining_command_families`, deferred in iteration 1) even though iteration 2 reviewed schedule, status, and doctor command families. Iteration 2 records `SL-007` through `SL-013`, but that ledger is absent from the reducer-owned search summary. Treat the debt as unresolved until the projection is reconciled.
- No frontier nodes are recorded.

## Dimension Expansion Map

- Saturated directions: none recorded.
- Completed pivots: none recorded.
- Failed pivots: none recorded.
- Audited overrides: none recorded.
- Council artifact references: none recorded.
- Selected review directions: correctness (iteration 1), security (iteration 2).
- Remaining frontier: none recorded; `traceability` and `maintainability` remain pending dimensions.

## 9. Search Ledger

### Reducer-owned search summary

- `searchCoverage`: covered `subcommand_coverage`; ruled out `workflow_parity`, `exit_code_mapping`, `confirm_gate`, and `metadata_alignment`; deferred `schedule_command_contract`, `status_read_only_contract`, `doctor_checker_contract`, and `remaining_metadata_alignment`; blocked none.
- `candidateCoverage`: covered 1; ruled out 4; deferred 1 (`remaining_command_families`); blocked 0.
- `searchDebt`: 1 item, `SL-006`, deferred with iteration-1 evidence that the remaining command families would be reviewed in the next pass.
- `ruledOutCandidates` and `cleanSearchProof`: 4 each, for workflow parity, confirm gates, exit-code mapping, and metadata alignment in the first iteration.

### Iteration-2 search evidence not reflected in the reducer summary

The iteration-2 state record contains one finding candidate (`argument_hint_scope` / `SL-007`) and six ruled-out candidates: `workflow_parity` (`SL-008`), `read_only_boundary` (`SL-009`), `confirm_gate` (`SL-010`), `checker_contract` (`SL-011`), `exit_code_mapping` (`SL-012`), and `schedule_action_flag_contract` (`SL-013`). The reducer-owned registry still reports only iteration-1 coverage and retains `SL-006`; this is an unresolved projection inconsistency, not evidence that iteration-2 checks were absent.

## 10. Audit Appendix

### Convergence and coverage

- Stop reason: `maxIterationsReached`; configured cap 2, actual iterations 2.
- New-finding ratios: iteration 1 = 1.0; iteration 2 = 0.5. Active findings: P0=0, P1=0, P2=2.
- Reducer convergence score: 0.50. Graph convergence score: 0.875; graph decision `STOP_BLOCKED` due 50% dimension coverage below the 80% threshold.
- Dimensions: correctness and security covered; traceability and maintainability pending.
- Terminal gates: evidence pass, scope pass, coverage fail (`missing-dimensions`). Failed required gate IDs: `coverage`.
- Release readiness: `in-progress`. The verdict and counts above are the values returned by `review-verdict.cjs`.

### Ruled-out claims

- Create workflow and auto/confirm parity matched; no create route runs a bots CLI verb.
- Run confirm checkpoint and exit-code mapping matched the run mode contract.
- Schedule action/identifier/flag handling matched CLI and scheduling mode documentation.
- Status workflows remained read-only; confirm checkpoints and exit mappings matched.
- Doctor checker path, root argument, strict flag, setup check, and 0/1/2 exit mapping matched the checker implementation.
- Other command descriptions and metadata matched; the `/bots:status` hint scope is the identified exception.

### Sources reviewed

The 21 paths in `review-scope-files.txt`; `.skilled/bin/bots.cjs`; `.skilled/skills/system-skilled-bots/runtime/`; `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs`; the execution, scheduling, and status mode references cited in the iteration artifacts; `deep-review-config.json`; `deep-review-state.jsonl`; `deep-review-findings-registry.json`; `deep-review-strategy.md`; and both iteration artifacts and deltas.

### Cross-reference appendix

#### Core Protocols

- `spec_code`: fail in both iterations on the run input-list omission and status `--all` hint/metadata mismatch.
- `checklist_evidence`: not applicable; no acceptance checklist is present in the declared command-file scope.

#### Overlay Protocols

- `skill_agent`: not applicable; no bot agent definition is in scope.
- `agent_cross_runtime`: not applicable; runtime mirrors are outside the declared target.
- `feature_catalog_code`: not applicable; no feature catalog is in scope.
- `playbook_capability`: not applicable; the manual testing playbook is outside the declared target.
