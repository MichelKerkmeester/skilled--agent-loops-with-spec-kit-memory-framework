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
system-skilled-bots documentation and guides against .skilled/bin/bots.cjs and runtime/lib/*.ts

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
Code changes, implementation quality outside the named documentation claims, and style preferences.

---

## 5. STOP CONDITIONS
Stop after 3 iterations. Treat convergence as telemetry because stopPolicy is max-iterations.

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
- P1 (Required): 0
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
Cross-checking the command reference against the CLI guards found a scoped documentation omission (iteration 1).
Reviewing the secret command guard and prompt byte handler against the command docs found two current mismatches (iteration 2).
Reviewing setup references against current call sites found a stale architecture cross-reference; the setup undo id contract itself has no conflicting doc claim (iteration 3).

---

## 9. WHAT FAILED
An initial broad search surfaced out-of-scope paths; follow-up searches were restricted to the manifest and named code surfaces (iteration 1).

---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### EAGAIN prompt read: `INSTALL-GUIDE.md:659` describes the empty-buffer EAGAIN path; this is separate from the newly handled Ctrl+C/Ctrl+D abort path. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: EAGAIN prompt read: `INSTALL-GUIDE.md:659` describes the empty-buffer EAGAIN path; this is separate from the newly handled Ctrl+C/Ctrl+D abort path.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Extra positional word: no contradictory documentation claim was found; the command reference displays one bot id and does not specify the error text. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Extra positional word: no contradictory documentation claim was found; the command reference displays one bot id and does not specify the error text.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Malformed drained request id suffix: the docs do not state that the reported id retains `.json`. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: Malformed drained request id suffix: the docs do not state that the reported id retains `.json`.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Missing job id as a documentation mismatch: no in-scope document shows a job undo record without its id or claims the id is optional; the guides only describe the generic `--remove` operation. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Missing job id as a documentation mismatch: no in-scope document shows a job undo record without its id or claims the id is optional; the guides only describe the generic `--remove` operation.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Secret list state mutation: the CLI returns from the read branch before `ensureIdentityState`, and the runtime listing only reads the index. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Secret list state mutation: the CLI returns from the read branch before `ensureIdentityState`, and the runtime listing only reads the index.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Secret value exposure through listing: `runtime/lib/secrets.ts:884-892` returns only name, backend, timestamps, and setter metadata; `.skilled/bin/bots.cjs:2490` prints name, backend, and timestamps. -- RULED OUT (iteration 2, 1 attempt)
- What was tried: Secret value exposure through listing: `runtime/lib/secrets.ts:884-892` returns only name, backend, timestamps, and setter metadata; `.skilled/bin/bots.cjs:2490` prints name, backend, and timestamps.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### Setup removal needing a user-supplied job id: `bots setup --remove` reads the recorded setup state and derives the uninstall command from its stored id; the documented command does not ask the operator to provide that id. -- RULED OUT (iteration 3, 1 attempt)
- What was tried: Setup removal needing a user-supplied job id: `bots setup --remove` reads the recorded setup state and derives the uninstall command from its stored id; the documented command does not ask the operator to provide that id.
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
- Dimension: maintainability.
- Focus area: not reviewed in this lineage.
- Reason: the configured maximum of three iterations has been reached.
- Rotation status: correctness, security, and traceability reviewed; maintainability remains uncovered at the cap.
- Blocked/productive carry-forward: the direct documentation-to-code and reference-to-call-site checks were productive; retain the bounded manifest and named code surfaces.
- Required evidence: a new authorized iteration budget would be needed to review maintainability.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: 11 bot skill docs and references listed in review-scope-files.txt; comparison surfaces are .skilled/bin/bots.cjs and .skilled/skills/system-skilled-bots/runtime/lib/*.ts.
- Behavior claims: cycle 01 implementation summary records recent enqueue, drain, secret prompt/list, and setup undo changes; treat those as pointers, then verify the current code.
- Reuse and conventions: CLI producers live in .skilled/bin/bots.cjs; runtime consumers and state transitions live under runtime/lib; docs are checked against these sources.
- Review risks and gaps: findings must identify a documentation line and a contradictory current code line. The code paths are comparison evidence, not findings outside the doc scope. resource-map.md is absent from the target spec folder, so the resource-map coverage gate is skipped.

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
The core documentation-to-code protocol remains partial because current mismatches are active; checklist evidence does not apply to this review target.

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 3 | Enqueue and secret-path mismatches remain active, and the setup-engine call-site reference is stale; exact pairs are in the iteration artifacts. |
| `checklist_evidence` | core | notApplicable | 3 | The target is skill documentation and runtime behavior, not a spec acceptance checklist. |
| `skill_agent` | overlay | pending | — | — |
| `agent_cross_runtime` | overlay | pending | — | — |
| `feature_catalog_code` | overlay | pending | — | — |
| `playbook_capability` | overlay | pending | — | — |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/skills/system-skilled-bots/SKILL.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/README.md | correctness, security, traceability | 3 | 1 P2 | partial |
| .skilled/skills/system-skilled-bots/ARCHITECTURE.md | correctness, security, traceability | 3 | 1 P2 | partial |
| .skilled/skills/system-skilled-bots/INSTALL-GUIDE.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | correctness, security, traceability | 3 | 1 P2 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/approval-ladder.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-execution/references/run-queue-and-answer.md | correctness, security, traceability | 3 | 1 P2 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-scheduling/references/schedule-lifecycle.md | correctness, security, traceability | 3 | 0 | partial |
| .skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md | correctness, security, traceability | 3 | 0 | partial |
<!-- MACHINE-OWNED: END -->
## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 3
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796345003084-kjg7y1, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-04T00:48:17Z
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
