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
system-skilled-bots runtime logic and the bots CLI front door: .skilled/bin/bots.cjs, runtime/lib/request-queue.ts, runtime/lib/request-drain.ts, runtime/lib/request-record.ts, runtime/lib/first-run-setup.ts, runtime/lib/setup-steps.ts

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Review only behavior defects in the six pre-bound files. Styling and tests outside the declared file list are not reviewed.

---

## 5. STOP CONDITIONS
Stop after the configured three iterations. Treat convergence as telemetry until that cap.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 1
- P2 (Suggestions): 1
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
Iteration 1: direct reads and targeted searches across the CLI parser, light runtime loader, drain short-circuit, queue claim, and drain outcome routing produced a bounded correctness review.
- Productive: trace caller-to-state-transition paths and check the visible exit mapping at the CLI boundary.
Iteration 2: traced request target metadata from enqueue into drain execution, and compared the persisted setup undo shape with its removal consumer.
Iteration 3: compared the bound runtime evidence with the spec, task list, and acceptance criteria; recorded both core protocols as blocked when their criteria remained placeholders.

---

## 9. WHAT FAILED
Iteration 1: no review approach failed. Runtime scenarios and tests were not run; conclusions are from source inspection only.
Iteration 3: `spec_code` and `checklist_evidence` could not pass because the packet requirements and checklist entries remain templates.

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### Event rendering call sites outside the six-file scope were not inspected, so no broader prompt-injection claim is made from the renderer alone. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Event rendering call sites outside the six-file scope were not inspected, so no broader prompt-injection claim is made from the renderer alone.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No checklist evidence was promoted to pass from source inspection alone; acceptance criteria explicitly require observed verification evidence. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No checklist evidence was promoted to pass from source inspection alone; acceptance criteria explicitly require observed verification evidence.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No code finding is inferred from the missing specification detail; formal spec alignment is deferred to the traceability pass. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No code finding is inferred from the missing specification detail; formal spec alignment is deferred to the traceability pass.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No implementation/spec contradiction was asserted from placeholder requirements. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: No implementation/spec contradiction was asserted from placeholder requirements.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No path traversal through a recorded repository file undo was established: `checkoutFile` rejects paths outside the allowed config and bot-definition forms before removal uses them. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No path traversal through a recorded repository file undo was established: `checkoutFile` rejects paths outside the allowed config and bot-definition forms before removal uses them.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No reproducible correctness defect was established in the reviewed parser, light-loader, empty-drain, request-claim, or outcome-routing paths. The review did not execute CLI scenarios or tests, so this is a bounded source inspection rather than runtime validation. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No reproducible correctness defect was established in the reviewed parser, light-loader, empty-drain, request-claim, or outcome-routing paths. The review did not execute CLI scenarios or tests, so this is a bounded source inspection rather than runtime validation.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No state-loss issue was established in the setup step writer's checked/apply path; it rereads and writes the record under the setup lock, and persists the apply result before reporting failure or waiting. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No state-loss issue was established in the setup step writer's checked/apply path; it rereads and writes the record under the setup lock, and persists the apply result before reporting failure or waiting.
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
- None yet.

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: maintainability remains unreviewed; the configured iteration cap has been reached.
- Focus area: review the six bound files for safe follow-on change cost only if an authorized continuation increases the cap.
- Reason: preserve the uncovered dimension without implying coverage in this run.
- Rotation status: correctness, security, and traceability reviewed once; maintainability not reviewed.
- Blocked/productive carry-forward: traceability blocked on unfinished packet sources; direct code-path tracing was productive for the two active findings.
- Required evidence: completed packet requirements and checklist evidence before a maintainability extension can close.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
The continuity frontmatter is scaffold metadata. The feature specification, tasks and acceptance criteria remain templates, so they do not define verified runtime behavior.

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts, .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts, .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts, .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts, .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts.
- Behavior claims: the supplied review focus names parsing, lazy loading, empty-drain behavior, outcome exit codes, request enqueue/claim/drain and first-run setup undo records.
- Reuse and conventions: inspect direct imports, return shapes and error handling inside the six scoped files.
- Review risks and gaps: acceptance criteria are scaffolded; tests and callers outside the six-file scope are not reviewed. The four configured dimensions exceed the three-iteration cap; maintainability cannot receive a separate pass unless the dispatcher changes the cap.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
Core protocols remain pending until the traceability iteration.

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | blocked | 3 | spec.md problem and REQ rows remain placeholders; no behavior requirement to compare. |
| `checklist_evidence` | core | blocked | 3 | AC-001, implementation tasks, and verification tasks remain placeholders. |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
Six files are bound by review-scope-files.txt.

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| `.skilled/bin/bots.cjs` | correctness | 1 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | correctness, security, traceability | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | correctness, security, traceability | 3 | 1 | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | security, traceability | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | security, traceability | 3 | 0 | reviewed |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | security, traceability | 3 | 1 | reviewed |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 3
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796339596530-y6lz3k, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-03T23:20:37Z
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
