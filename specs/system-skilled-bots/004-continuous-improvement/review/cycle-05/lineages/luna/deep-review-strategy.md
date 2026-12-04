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
system-skilled-bots tests: the vitest suite under .skilled/skills/system-skilled-bots/runtime/tests against runtime/lib and .skilled/bin/bots.cjs, with weight on the code cycles 01 to 04 changed (answer.ts, channel-setup.ts, first-run-setup.ts, request-drain.ts, secrets.ts, setup-steps.ts, bots.cjs)

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Review only test defects in the declared JavaScript runtime and CLI surfaces. Rust crate behavior is outside scope.

---

## 5. STOP CONDITIONS
Stop after two iterations. Convergence is telemetry until the max-iterations stop.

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
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
Direct source-to-test comparison was productive: exact CLI and step assertions separated covered fixes from the missing post-expiry and remedy cases (iteration 1).

Security review paired secret-storage/redaction assertions and actor-resolution code with its tests; the Darwin-only `--as` PTY path exposed a platform coverage gap (iteration 2).

---

## 9. WHAT FAILED
An initial exploratory search used the entire test directory instead of the pre-bound 20-file list; out-of-bound results were discarded and the deviation is recorded in iteration 1. Keep future searches on the exact file list (iteration 1).

Iteration 1's write-once delta finding rows omitted the class/scope/surface metadata; the reducer registry therefore lacks those fields although the gateway state record retains them. The delta cannot be rewritten, so synthesis must use the recorded state details and disclose this registry limitation (iteration 2).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### No additional defect was confirmed in the covered secret storage, keychain argv, output-redaction, or delivery-withholding assertions above. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No additional defect was confirmed in the covered secret storage, keychain argv, output-redaction, or delivery-withholding assertions above.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No defect was confirmed in the direct off-roster refusal assertions for answer handling; the reported gap is specifically the CLI's TTY `--as` channel-link path on non-Darwin hosts. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No defect was confirmed in the direct off-roster refusal assertions for answer handling; the reported gap is specifically the CLI's TTY `--as` channel-link path on non-Darwin hosts.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No P0 or P1 test defect was confirmed in this correctness pass. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No P0 or P1 test defect was confirmed in this correctness pass.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The configured grant-duration path is covered for the requested interval; only the post-expiry next-decision boundary remains uncovered (finding 3). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The configured grant-duration path is covered for the requested interval; only the post-expiry next-decision boundary remains uncovered (finding 3).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The listed parser, channel setup, first-run pending-step, own-tunnel, removal-flag, and keychain byte-bound cases have specific assertions in the scoped tests cited above. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The listed parser, channel setup, first-run pending-step, own-tunnel, removal-flag, and keychain byte-bound cases have specific assertions in the scoped tests cited above.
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
Parser behavior for enqueue, unknown-verb help, channel secret-name validation, setup removal flags, pending channel steps, own-tunnel tool-step omission, and keychain byte bounds has scoped assertions (iteration 1; see the iteration artifact for file:line evidence).

Secret file permissions, value-free keychain argv, stdout/stderr redaction, delivery withholding, and off-roster answer refusal have direct security assertions (iteration 2; see the iteration artifact for file:line evidence).

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: traceability.
- Focus area: bounded code-to-test cross-reference integrity and named integration touchpoints.
- Reason: security coverage is complete for this pass; traceability is the next configured dimension.
- Rotation status: correctness and security reviewed; traceability and maintainability remain.
- Blocked/productive carry-forward: direct source-to-test comparison was productive; keep the exact pre-bound file list.
- Required evidence: exact scoped source/test pairs and any protocol status that can be evidenced within scope.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
No external continuity was loaded. The bounded snapshot below records only the operator-provided behavior claims and the pre-bound review scope.

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/answer.ts, .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts, .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts, .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts, .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts, .skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts.
- Behavior claims: the operator-listed public behavior changes and test-quality failure modes in the configured focus.
- Reuse and conventions: tests should assert externally visible outcomes and isolate timers, environment, and temporary state.
- Review risks and gaps: the bounded scope excludes Rust crate files and all paths not in the supplied scope list.
- Resource-map status: resource-map.md not present; skipping coverage gate.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | notApplicable | 1 | Test-defect-only target has no spec file in scope. |
| `checklist_evidence` | core | notApplicable | 1 | No acceptance-checklist artifact is in the pre-bound file list. |
| `skill_agent` | overlay | notApplicable | 1 | Caller-agent alignment is outside this test-defect pass. |
| `agent_cross_runtime` | overlay | notApplicable | 1 | Cross-runtime parity is outside the JavaScript-only scope. |
| `feature_catalog_code` | overlay | notApplicable | 1 | Feature-catalog alignment is outside this test-defect pass. |
| `playbook_capability` | overlay | notApplicable | 1 | Playbook alignment is outside this test-defect pass. |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
Pre-bound scope, in the order supplied by the lineage scope file.

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/answer.vitest.ts | correctness | 1 | 0 P0, 0 P1, 2 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-run.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts | correctness | 1 | 0 P0, 0 P1, 1 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/secrets.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts | correctness | 1 | 0 P0, 0 P1, 0 P2 | reviewed |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796356943641-754yyg, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=spec_code, checklist_evidence; overlay=skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability
- Started: 2026-12-04T04:07:03Z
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
