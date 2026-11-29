# Deep Review Report

## 1. Executive Summary

- **Overall verdict: FAIL**
- **hasAdvisories: false**
- **Active findings used by the verdict:** P0=0, P1=1, P2=1.
- **Planning trigger:** `/speckit:plan` is required. The terminal coverage gate failed with `traceability-incomplete`; COD-001 also remains an active P1.
- **Release readiness:** `in-progress`.
- **Synthesis self-check:** Hunter re-read the real checker and installer path; Skeptic considered the named floor detail, direct installer guard, and successful-checker test; Referee confirmed COD-001 at P1. No severity change was made. COD-002 is P2 and did not require P0/P1 adjudication.
- **Scope summary:** This codex lineage completed 6 iterations on frontier node `F-1-005`, covering correctness, security, traceability, maintainability, and traceability fallback. Review actions followed the 380-path fixed scope list. Only seeded rows F001 and F002 were reached on this frontier; they describe the same checker-to-installer behavior and are represented as COD-001. The lineage did not claim a review of all 24 seeded rows or every file produced by phases 001–014.
- **Operator review focus:** “Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it.”
- **Test execution:** Test sources were reviewed for the cited cases; this read-only review lineage did not execute test suites.

## 2. Planning Trigger

`/speckit:plan` is required because the review verdict is FAIL.

### Planning Packet

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "COD-001",
      "severity": "P1",
      "title": "Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)",
      "dimension": "correctness",
      "fileLine": ".skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592",
      "case": "Install a bot whose cron fires more often than every 15 minutes while the real checker is enabled.",
      "findingClass": "cross-consumer",
      "scopeProof": "The installer, checker, CLI, focused tests, manual playbook, and feature catalog are in the fixed scope list; contracts/refusals.md is context-only evidence.",
      "affectedSurfaceHints": [
        "bots schedule install refusal result and stderr",
        "manual playbook claim",
        "phase-002 AC-005 completion evidence"
      ],
      "recommendation": "Preserve and return the named checker invariant as the top-level installer refusal for this case, while retaining the generic wrapper for unrelated checker failures."
    },
    {
      "id": "COD-002",
      "severity": "P2",
      "title": "Retention can delete a same-tail run folder outside the intended Skilled tree",
      "dimension": "security",
      "fileLine": ".skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482",
      "case": "During rebuild, a valid record names an existing external directory whose parent ends with .skilled/skills/.state/system-skilled-bots/<identity>/runs; the suffix checks pass and retention recursively removes it.",
      "findingClass": "class-of-bug",
      "scopeProof": "status-index.ts, run-record.ts, and state-root.ts are in the fixed code scope list.",
      "affectedSurfaceHints": [
        "bots status --rebuild",
        "run-folder retention",
        "local run-record ingestion"
      ],
      "recommendation": "Bind the run folder to the canonical resolved Skilled-tree root for that identity before recursive deletion; reject records that name a different root."
    }
  ],
  "remediationWorkstreams": [
    {
      "priority": "P1",
      "findingIds": ["COD-001"],
      "actions": [
        "Make the real-checker routine-floor failure retain the registered top-level refusal or amend the public refusal contract and all callers consistently.",
        "Add an installer test that runs the real checker for a sub-15-minute cron and asserts the public reason and exit behavior.",
        "Reconcile phase-002 AC-005 and the routine-floor manual scenario with the verified real-checker behavior; remove the unsupported Met claim until its evidence covers that path."
      ]
    },
    {
      "priority": "P2 advisory",
      "findingIds": ["COD-002"],
      "actions": [
        "Bind retention deletion to the canonical resolved Skilled-tree root for the identity.",
        "Add a regression case for a real external directory with the expected suffix, alongside the existing symlink and different-identity cases."
      ]
    }
  ],
  "specSeed": [
    "Clarify whether routine-floor-15-minutes is required as the top-level schedule-install refusal or may appear only in checker detail.",
    "Align phase-002 AC-005 and the manual-testing playbook's one-minute-cron expected signal with the chosen public refusal shape.",
    "Specify that status retention may remove only a run folder resolved beneath the canonical identity-specific Skilled runs directory."
  ],
  "planSeed": [
    "Trace and fix installer checker-result handling for routine-floor-15-minutes without changing unrelated checker-failed behavior.",
    "Add a real-checker end-to-end installer regression assertion for the floor case; then update AC-005 and the manual scenario evidence.",
    "Constrain pruneRunFolder to the canonical resolved identity runs root and test a same-tail external real directory."
  ],
  "findingClasses": ["cross-consumer", "class-of-bug"],
  "affectedSurfacesSeed": [
    "bots schedule install refusal result and stderr",
    "manual playbook claim",
    "phase-002 AC-005 completion evidence",
    "bots status --rebuild",
    "run-folder retention",
    "local run-record ingestion"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry

### COD-001 — P1, correctness — Active

**Routine-floor installs expose the wrapper reason instead of the registered refusal (F001, F002)** — `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595`.

- **Evidence:** The checker emits `routine-floor-15-minutes` at `bot-check.cjs:299-301`; `installer.ts:592-595` wraps a nonzero checker result as `checker-failed`; the later direct guard at `installer.ts:619-621` can return the named floor refusal but is not reached on the real-checker failure. The CLI prints the top-level reason (`.skilled/bin/bots.cjs:1757-1761,1775-1777`). The floor unit test uses a successful checker stub (`installer.vitest.ts:437-442`). The scoped manual playbook names `routine-floor-15-minutes` as the install refusal (`manual-testing-playbook.md:612`), and phase-002 AC-005 is marked `Met` (`002-routine-layer/acceptance-criteria.md:60`). The refusal contract row at `contracts/refusals.md:91` was read as context only.
- **Impact:** UNKNOWN — the structured finding record does not provide an impact field.
- **Case:** A bot's cron fires more often than every 15 minutes while the real checker is enabled.
- **Recommendation:** Preserve and return the named checker invariant as the top-level installer refusal for this case, while retaining the generic wrapper for unrelated checker failures.
- **Disposition:** Active; first seen iteration 1, refined in iterations 5 and 6.
- **Finding class:** `cross-consumer`.
- **Scope proof:** The code, CLI, tests, manual playbook, and feature catalog are in the fixed scope list; the refusal contract is context only.
- **Affected surface hints:** schedule-install refusal result and stderr; manual playbook claim; phase-002 AC-005 completion evidence.

### COD-002 — P2, security — Active

**Retention can delete a same-tail run folder outside the intended Skilled tree** — `.skilled/skills/system-skilled-bots/runtime/lib/status-index.ts:482`.

- **Evidence:** The record validator accepts a nonempty `evidence.runFolder` (`run-record.ts:321-326`); the index stores it (`status-index.ts:307-329`); retention passes the stored path through the suffix-based guard and recursively removes it (`status-index.ts:479-497,539-546,570-573`). The normal producer constructs paths under the resolved Skilled tree (`state-root.ts:511-530`), but that canonical root is not bound to the pruning guard.
- **Impact:** UNKNOWN — the structured finding record does not provide an impact field.
- **Case:** During rebuild, a valid record names an external real directory whose parent has the expected identity/runs suffix; retention accepts the suffix and recursively removes the directory.
- **Recommendation:** Bind the run folder to the canonical resolved Skilled-tree root for that identity before recursive deletion; reject records that name a different root.
- **Disposition:** Active; first seen iteration 2.
- **Finding class:** `class-of-bug`.
- **Scope proof:** `status-index.ts`, `run-record.ts`, and `state-root.ts` are in the fixed code scope list.
- **Affected surface hints:** `bots status --rebuild`; run-folder retention; local run-record ingestion.

## 4. Remediation Workstreams

1. **P1 — COD-001, required:** Preserve the named routine-floor refusal on the real-checker install path, add a real-checker regression test, and reconcile AC-005 and the manual scenario's expected signal. The present direct-guard unit test does not cover the earlier checker-failure branch.
2. **P2 advisory — COD-002:** Bind recursive retention deletion to the canonical resolved identity runs root and cover the same-tail external-directory case. Existing tests cover symlinks and a different identity path, not this case.

## 5. Spec Seed

- Define the public `schedule install` reason for a checker-detected routine-floor failure, including the relationship between a top-level refusal and nested checker detail.
- Keep AC-005 marked `Met` only after a test covers the public real-checker path, and align the manual-testing playbook with the chosen reason and exit behavior.
- State that `status --rebuild` retention may delete only a folder resolved beneath the canonical identity-specific runs directory.

## 6. Plan Seed

- Trace the checker failure from `bot-check.cjs` through `installSchedule` and `installerRefusal`; preserve `routine-floor-15-minutes` as the public reason for this known invariant while keeping generic failures wrapped.
- Add a regression test through the real checker and schedule-install CLI path, then update AC-005 and the routine-floor manual scenario with the observed output.
- Resolve and validate each run folder against the canonical identity root before recursive deletion; add a test for a real external folder with a matching suffix.
- Re-run the affected installer, checker, status-index, and CLI test suites after the fixes; retain the existing symlink and cross-identity checks.

## 7. Traceability Status

### Core Protocols

| Protocol | Status | Evidence | Unresolved drift |
|---|---|---|---|
| `spec_code` | **FAIL** | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts:592-595,619-621`; `bot-check.cjs:299-301`; `manual-testing-playbook.md:612`; contract context `contracts/refusals.md:91` | Real-checker path returns top-level `checker-failed` before the registered install refusal. |
| `seeded_findings` | **PASS** | `installer.ts:592-595`; `bot-check.cjs:299-301` | F001 and F002 remain one current checker-to-installer behavior. |
| `checklist_evidence` | **FAIL** | `002-routine-layer/acceptance-criteria.md:60`; `installer.vitest.ts:437-442`; `manual-testing-playbook.md:612`; `installer.ts:592-595` | AC-005 is marked `Met` and the playbook names the install refusal, while the floor-specific test exercises only the successful-checker direct guard. |

### Overlay Protocols

| Protocol | Status | Evidence / reason |
|---|---|---|
| `skill_agent` | pending | No skill-agent contract surface was selected in this F-1-005 lineage. |
| `agent_cross_runtime` | pending | No caller-agent or runtime-mirror surface was selected in this F-1-005 lineage. |
| `feature_catalog_code` | partial | The scoped launchd feature entry agrees with the full-access TTY refusal (`feature-catalog/scheduling/launchd-installer.md:38`); this was a bounded path check, not a catalog-wide audit. |
| `playbook_capability` | **FAIL** | The scoped one-minute-cron playbook claim names the installed refusal at `manual-testing-playbook.md:612`; the real-checker path returns top-level `checker-failed`. |

**AC_COVERAGE:** `exempt` — the target root `specs/system-skilled-bots/003-openbot-parity-build` has no `acceptance-criteria.md` or `implementation-summary.md` to score.

## 8. Deferred Items

- The sole frontier node `F-1-005` is `answered`; no node is recorded as `blocked` or `exhausted`, and `nextDimension` is null.
- The bound fixed scope omits `slot-lister.ts` and `contracts/refusals.md`, although F-1-005 names them. `contracts/refusals.md` was used as context only; no code claim was made about the omitted `slot-lister.ts` path.
- The 24 seeded findings include phase-013 and phase-014 records. This lineage confirms F001/F002 only; the other seed rows were outside the evidence reached on this frontier.
- COD-002 remains advisory because the scenario requires a local run record to name a real external directory with the expected suffix; no test execution was performed in this read-only review.

## Dimension Expansion Map

- **Frontier node:** `F-1-005`, depth 1 of 3, status `answered`; all four canonical review dimensions are recorded complete, followed by two traceability fallback passes.
- **Sub-target proposals:** none recorded.
- **Remaining frontier:** none.
- **Divergence pivots:** no starts, completions, failures, overrides, or saturated directions were recorded.
- **Graph coverage discrepancy:** the lineage registry and review state show all four dimensions covered and the node answered, while `convergence.cjs` reported graph-side `dimensionCoverage: 0` and `STOP_BLOCKED`. The terminal coverage gate separately failed with `traceability-incomplete`. This graph-state mismatch is why the terminal stop still yields a FAIL verdict; follow up with `/doctor:deep-loop --scope=review` before relying on graph coverage in a rerun.

## 9. Search Ledger

- **Required bug classes:** `contract_mismatch`, `checklist_evidence`, `unsupported_verb`, and `stale_test_shape` are all covered.
- **Search debt:** 0.
- **Blocked search scope:** `slot-lister.ts` and `contracts/refusals.md` are outside the fixed review-scope list.
- **Candidate coverage:** covered classes include checklist evidence, contract mismatch, cross-phase write overlap, duplicated-rule ownership, `F-1-005`, module coupling, path containment, refusal mapping, stale test shape, test maintenance, and unsupported verb.
- **Ruled-out candidate classes:** `activity_group_mapping`, `cross_phase_write_overlap`, `duplicated_rule_ownership`, `full_access_tty_refusal_mismatch`, `independent_stale_test_shape`, `independent_status_index_refusal_mismatch`, `independent_test_shape_defect`, `independent_test_shape_issue`, `module_coupling`, `refusal_mapping`, `runtime_import_cycle`, `scenario_recheck_coverage`, `shell_command_injection`, `stale_test_shape`, `state_transition`, `unintentional_phase_collision`, `unsupported_pbots_check_verb_in_manual_testing_playbook`, `unsupported_verb`, and `xml_injection`.
- **Clean-search proofs:**
  - `SL-002` `state_transition`: activity grouping matched the reviewed phase-001 mapping.
  - `SL-004` `xml_injection`: reviewed plist values and keys pass through XML escaping.
  - `SL-005` `shell_command_injection`: reviewed cron input does not form shell source.
  - `SL-008` `stale_test_shape`: no independent stale expected shape was confirmed.
  - `SL-009` `cross_phase_write_overlap`: no unintended cross-phase ownership collision was confirmed in the reviewed overlap.
  - `SL-010` `module_coupling`: no runtime cycle or duplicate group-id source was found.
  - `SL-011` `duplicated_rule_ownership`: no separate duplicate-rule maintenance finding was confirmed.
  - `SL-013` `unsupported_verb`: no unsupported `pbots check` verb remains in the searched playbook.
  - `SL-014` `scenario_recheck_coverage`: no unsupported completion claim was found in the phase-013 recheck rows.
  - `SL-015` `refusal_mapping`: status-index and full-access TTY mappings did not show an independent mismatch.
- **Finding-linked search:** `SL-012` and `SL-016` attach phase-002 AC-005 and the manual-playbook expected reason to COD-001; they are evidence of the existing finding, not distinct issues.

## 10. Audit Appendix

### Convergence Summary

- **Iterations:** 6.
- **Stop reason:** `blockedStop`, reached after the same `dimensionCoverageGate` blocker repeated without a new distinct finding.
- **Last convergence decision:** `STOP`; graph decision `STOP_BLOCKED` with graph-side `uncovered_dimensions`; local frontier state reports `F-1-005` answered.
- **Local dimension coverage:** 4/4 canonical dimensions.
- **Terminal gates:** evidence **PASS** (`all-findings-cited`); scope **PASS** (`all-findings-in-scope`); coverage **FAIL** (`traceability-incomplete`). Failed required gate: `coverage`.
- **Synthesis verdict:** `FAIL`; active P0=0, P1=1, P2=1; `hasAdvisories=false`; search debt=0.
- **Release readiness:** `in-progress` because the stop reason is not `converged` and no P0 is active.

### Cross-reference Appendix

#### Core Protocols

- `spec_code`: fail — COD-001 remains active; the real-checker branch and registered install refusal disagree at the public top-level reason.
- `seeded_findings`: pass — F001 and F002 identify the same current path.
- `checklist_evidence`: fail — AC-005 and the manual scenario claim the named refusal while the focused test uses the successful-checker stub.

#### Overlay Protocols

- `skill_agent`: pending for this frontier lineage.
- `agent_cross_runtime`: pending for this frontier lineage.
- `feature_catalog_code`: partial; one scoped schedule-install entry was checked.
- `playbook_capability`: fail for the one-minute-cron refusal claim at `manual-testing-playbook.md:612`.

### Ruled-Out Claims and Source Notes

- Phase 001 and Phase 002 both touch `status.ts`; Phase 002 explicitly extends the Phase 001 activity/status seam (`001-activity-and-actor/tasks.md:54-55,71-72`; `002-routine-layer/tasks.md:82-84`). Their reviewed installer changes cover different tasks, so no unintended write collision was confirmed.
- The targeted Phase 014 search found no references to the reviewed F-1-005 paths; that negative check is limited to those named path references and is not a full phase-014 documentation audit.
- The phase-013 recheck reviewed all 33 rows. It separates mismatch counts from fixes, and preserves BOT-036/BOT-038 as product failures rather than scenario passes (`tasks.md:161,165`; `scratch/failures.md:9-10`; `scratch/results.csv:37,39`).
- Status-index failure names and `--rebuild` repair guidance match their focused tests; the full-access TTY refusal matches parser, test, and scoped docs.
- Sources reviewed include all six iteration narratives and deltas, the lineage configuration/state/registry/strategy, the fixed review-scope list, relevant installer/checker/status code and tests, phase-002 AC-005, phase-013 task/recheck/failure/result records, the scoped manual playbook and feature catalog, the targeted Phase 014 task search recorded in iteration 4, the review workflow YAML, and the terminal-gates output.

### Workflow Boundaries

- The resource-map emission step was skipped because this lineage was instructed not to write a coverage surface; the target's `resource_map_present` value is false, so no resource-map coverage section applies.
- Git staging was skipped under the explicit no-git-write instruction and the fan-out lineage artifact binding.
- Continuity save was skipped because the prompt expressly prohibits `generate-context.js`; no file outside this lineage was created or modified.
