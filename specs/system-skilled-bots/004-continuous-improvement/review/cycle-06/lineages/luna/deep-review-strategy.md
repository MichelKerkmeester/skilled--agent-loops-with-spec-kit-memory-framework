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
system-skilled-bots runtime logic under failure: state-root locking and atomic writes, the request queue, drain and answer paths, run and result records, routines and the cron translator in .skilled/skills/system-skilled-bots/runtime/lib and .skilled/bin/bots.cjs

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] security
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Implementation changes, the Rust crate, and the cycle-01 fixes named in the operator focus are outside this review. Only defects in the pre-bound runtime files are in scope.

---

## 5. STOP CONDITIONS
Stop after exactly one iteration at maxIterations=1. Convergence is telemetry only under stopPolicy=max-iterations.

---

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 2
- P2 (Suggestions): 1
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
 - Focused transition tracing from marker creation through inbox publication and claim through dispatch exposed two independent crash windows. (iteration 1)

---

## 9. WHAT FAILED
- Cron DST handling and imported result-ledger recovery could not be closed from the pre-bound files reviewed in this pass; they remain explicit search debt. (iteration 1)

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### Concurrent duplicate answer to one needs-you item: the per-item lock wraps the locked read/update (`answer.ts:371-377`, `418-445`). -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Concurrent duplicate answer to one needs-you item: the per-item lock wraps the locked read/update (`answer.ts:371-377`, `418-445`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Concurrent duplicate enqueue with a healthy process: the exclusive seen-marker creation allows one same-key enqueue to win (`request-queue.ts:161-169`). The crash gap after that marker is covered by finding 1. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Concurrent duplicate enqueue with a healthy process: the exclusive seen-marker creation allows one same-key enqueue to win (`request-queue.ts:161-169`). The crash gap after that marker is covered by finding 1.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Cycle-01 exclusions supplied by the dispatcher were not reopened. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Cycle-01 exclusions supplied by the dispatcher were not reopened.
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
- Dimension: security
- Focus area: trust boundaries and authorization in the same pre-bound runtime files
- Reason: correctness was reviewed in this iteration; the configured one-iteration cap is reached
- Rotation status: remaining
- Blocked/productive carry-forward: queue state-transition tracing was productive; cron slot enumeration and result-ledger crash recovery remain blocked by scope and pass budget
- Required evidence: authorization checks, input validation boundaries, and caller-to-runtime paths in the listed files

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
Context lookup found only sibling-lineage setup traces; no sibling review artifacts were treated as source evidence. The operator supplied the cycle-01 exclusions and the Rust scope boundary.

### Bounded Context Snapshot

- Target pointers: the 15 paths in specs/system-skilled-bots/004-continuous-improvement/review/cycle-06/lineages/luna/review-scope-files.txt, covering .skilled/bin/bots.cjs and system-skilled-bots runtime library files.
- Behavior claims: the operator focus calls for correctness under lock races, crash recovery, idempotency, and schedule clock or timezone edges.
- Reuse and conventions: review only the pre-bound files; the code remains read-only and untrusted input.
- Review risks and gaps: resource-map.md is absent; the Rust crate and six cycle-01 fixes are excluded.
- Retrieval: the context lookup found only sibling-lineage setup traces, which were not used as source evidence.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `checklist_evidence` | core | [pending/pass/partial/fail/blocked] | [N] | [details] |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/result-ledger.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/cron-translator.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/slot-accounting.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/chain.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/activity.ts | [none] | [none] | [0] | pending |
| .skilled/skills/system-skilled-bots/runtime/lib/run-history.ts | [none] | [none] | [0] | pending |

<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 1
- Convergence threshold: 0.1
- Stop policy: max-iterations; convergence is telemetry only
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796360398699-g6nv7a, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=spec_code, checklist_evidence, overlay=skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability
- Started: 2026-12-04T05:04:55.000Z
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
