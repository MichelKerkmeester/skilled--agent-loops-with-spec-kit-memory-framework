---
title: Deep Review Strategy Template
description: Runtime template copied to review/ during initialization to track review progress, dimension coverage, findings, and outcomes across iterations.
trigger_phrases:
  - "deep review strategy template"
  - "review dimension tracking"
  - "exhausted review approaches"
  - "review session tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking Template

Runtime template copied into the resolved `{artifact_dir}/` during initialization. Tracks review progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep review session. Records which dimensions remain, what was found (P0/P1/P2), what review approaches worked or failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{artifact_dir}/deep-review-strategy.md` and populates Topic, Review Dimensions, Known Context, and Review Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, reviews the assigned dimension/files, updates findings, marks dimensions complete, and sets new Next Focus.
- **Mutability:** Mutable, updated by both orchestrator and agents throughout the session.
- **Protection:** None (shared mutable state). Orchestrator validates consistency on resume.
- **Ownership:** Machine-managed metrics and coverage blocks are wrapped in explicit ownership markers. Human commentary and operator overrides live outside those markers.

---

## 2. TOPIC
system-skilled-bots slash commands and their assets: /bots:create, /bots:run, /bots:schedule, /bots:status and /doctor:bots command docs, their auto/confirm workflow YAML and presentation assets, and the command metadata, checked against .skilled/bin/bots.cjs, runtime/ and the mode packets

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
- No style preferences or cleanup suggestions.
- No source-code fixes; command files are the only finding scope.
- Comparator code, runtime files, mode packets, and this packet provide context only.

---

## 5. STOP CONDITIONS
- Stop after iteration 2 (stopPolicy: max-iterations); convergence before that is telemetry only.
- Run terminal gates before synthesis and record stopReason: maxIterationsReached.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 0
- P2 (Suggestions): 2
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
- Initialization used the dispatcher-bound 21-file scope manifest and verified every listed file exists (iteration 0).
- Directly compared create/run command docs, auto/confirm YAML, presentation and metadata against the CLI and owning mode references; this isolated the channel setup omission (iteration 1).
- Compared schedule/status/doctor auto and confirm behavior, read-only boundaries, flag support, checker path and exits against the CLI and mode packets; this isolated one over-broad status argument hint (iteration 2).

---

## 9. WHAT FAILED
- The status argument hint and metadata show `--all` without its status/inbox restriction, although the CLI accepts it only for those views (iteration 2).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### No create workflow path runs the bots CLI: both variants state they run no shell command/CLI verb, consistent with the router's no-Bash boundary. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No create workflow path runs the bots CLI: both variants state they run no shell command/CLI verb, consistent with the router's no-Bash boundary.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No doctor checker script-path, root-argument, strict-flag or exit-code mismatch. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No doctor checker script-path, root-argument, strict-flag or exit-code mismatch.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No metadata mismatch for the four `/bots:*` command descriptions and hints; the status hint's accepted-flag scope is the one exception, tracked above. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No metadata mismatch for the four `/bots:*` command descriptions and hints; the status hint's accepted-flag scope is the one exception, tracked above.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No missing confirm checkpoint or auto/confirm command divergence in schedule, status or doctor. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No missing confirm checkpoint or auto/confirm command divergence in schedule, status or doctor.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No missing run confirm gate: the checkpoint precedes every CLI command and matches the presentation point. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No missing run confirm gate: the checkpoint precedes every CLI command and matches the presentation point.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No read-only workflow invokes a mutating verb. Status uses `status`, `activity`, `inbox` and `routines`; doctor uses the checker and `setup --check --json`. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No read-only workflow invokes a mutating verb. Status uses `status`, `activity`, `inbox` and `routines`; doctor uses the checker and `setup --check --json`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No run exit-code mismatch: the command assets and run mode reference agree on codes 0 through 5. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No run exit-code mismatch: the command assets and run mode reference agree on codes 0 through 5.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No schedule install flag-order mismatch: the CLI parser accepts the YAML's `--repo`, `--full-access`, `--port` and `--team` forms, with the stated action/id restrictions. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No schedule install flag-order mismatch: the CLI parser accepts the YAML's `--repo`, `--full-access`, `--port` and `--team` forms, with the stated action/id restrictions.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No supported-job identifier mismatch: `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>` and `drain` are described consistently across the command workflow and scheduling mode; unsupported flag/action combinations are refused by the CLI. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No supported-job identifier mismatch: `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>` and `drain` are described consistently across the command workflow and scheduling mode; unsupported flag/action combinations are refused by the CLI.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

<!-- /ANCHOR:exhausted-approaches -->
## 10A. SATURATED / SWEPT DIMENSIONS AND EXPANSION FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

## 11. RULED OUT DIRECTIONS
[Review angles that were investigated and definitively eliminated -- consolidated from iteration dead-end data]
- [Approach]: [Why ruled out] (iteration N, evidence: [source])

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: traceability
- Focus area: reconcile the remaining cross-references across the 21 command files, CLI and mode packets.
- Reason: traceability and maintainability remain unreviewed, but the configured two-iteration cap is reached after this pass.
- Rotation status: correctness and security completed; traceability next; maintainability remains unreviewed.
- Blocked/productive carry-forward: direct command-to-handler tracing was productive; the max-iteration stop prevents another pass.
- Required evidence: command-file line plus contradicting CLI or mode-packet line for every reported mismatch.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
Continuity ladder and lexical retrieval were checked before the review. The handover is absent; the implementation summary, spec, and decision record were read. The lexical lookup for the exact command-assets/CLI/mode-packet phrase returned a clean no-hit (ripgrep exit 1). The resource map is absent.

### Bounded Context Snapshot
- Target pointers: dispatcher-bound scope manifest has 21 command files; the comparator paths are .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/, the /doctor:bots checker, mode packets, and .skilled/skills/system-skilled-bots/command-metadata.json.
- Behavior claims: review the operator focus as written in config, including each step command, auto/confirm agreement, metadata alignment, read-only behavior, and confirm-mode gates. Findings must cite an in-scope command line and a contradicting comparator line.
- Reuse and conventions: implementation summary reports earlier cycle fixes to CLI refusals and documentation; decision record notes prior CLI line-anchor drift. Those facts motivate direct checks but do not establish current defects.
- Review risks and gaps: no handover or resource map; the scope is pre-bound, so discovery must not broaden it. The CLI/runtime and mode packets are read-only context.
---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | fail | 2 | Run workflow/presentation omit `channel setup`; status argument hint and metadata allow `--all` for views the CLI rejects. |
| `checklist_evidence` | core | notApplicable | 1 | The pre-bound target contains command surfaces and metadata, not an acceptance checklist. |
| `skill_agent` | overlay | notApplicable | 1 | No bot agent definition is in the pre-bound target. |
| `agent_cross_runtime` | overlay | notApplicable | 1 | Runtime mirrors are outside this command-file review. |
| `feature_catalog_code` | overlay | notApplicable | 1 | No feature catalog is in the pre-bound target. |
| `playbook_capability` | overlay | notApplicable | 1 | The manual testing playbook is outside this command-file review. |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/commands/bots/assets/bots-create-auto.yaml | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-create-confirm.yaml | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-create-presentation.txt | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-run-auto.yaml | correctness | 1 | 0 P0, 0 P1, 1 P2 | complete |
| .skilled/commands/bots/assets/bots-run-confirm.yaml | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-run-presentation.txt | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-schedule-auto.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-schedule-confirm.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-schedule-presentation.txt | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-status-auto.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-status-confirm.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/assets/bots-status-presentation.txt | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/create.md | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/run.md | correctness | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/schedule.md | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/bots/status.md | security | 2 | 0 P0, 0 P1, 1 P2 | complete |
| .skilled/commands/doctor/assets/doctor-bots-auto.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/doctor/assets/doctor-bots-confirm.yaml | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/doctor/assets/doctor-bots-presentation.txt | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/commands/doctor/bots.md | security | 2 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/command-metadata.json | security | 2 | 0 P0, 0 P1, 1 P2 | complete |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.1
- Stop policy: max-iterations
- Session lineage: sessionId=fanout-luna-1796348560447-gbirdp, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: deep-review-findings-registry.json
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=spec_code, checklist_evidence, overlay=skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability
- Started: 2026-12-04T01:51:09Z
<!-- MACHINE-OWNED: END -->

---

## 17. EXAMPLE (POPULATED)

Reference snippet showing a partially populated strategy file mid-review. Use this as a visual anchor when opening a live strategy doc.

```markdown
## 1. REVIEW CHARTER
- Target: .skilled/skills/system-deep-loop/deep-research (skill, v1.4.0)
- Dimensions: correctness, test-coverage, cross-runtime-parity, observability
- Stop conditions: rolling newInfoRatio < 0.08 for 2 iterations OR all dimensions converged OR max=7 reached
- Success criteria: zero P0 in correctness; test-coverage P0 resolved or deferred with rationale

## 4. NEXT FOCUS
- Dimension: test-coverage
- Files: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs, .skilled/skills/system-spec-kit/runtime/cli/tests/deep-research-contract-parity.vitest.ts
- Why: Iteration 2 surfaced a P0 (convergence-path coverage gap); needs a focused follow-up before correctness can terminate PASS.

## 9. COVERAGE MATRIX
| Dimension            | Status     | Iterations touched |
|----------------------|------------|--------------------|
| correctness          | converged  | 1                  |
| test-coverage        | converging | 2, 4               |
| cross-runtime-parity | converging | 3                  |
| observability        | converging | 4                  |
```
