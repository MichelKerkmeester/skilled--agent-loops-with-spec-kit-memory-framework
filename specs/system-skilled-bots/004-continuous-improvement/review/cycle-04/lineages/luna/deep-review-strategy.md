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
Review: system-skilled-bots CLI UX: the bots CLI (.skilled/bin/bots.cjs) and the runtime text it prints: help and usage lines, refusal and error messages, exit codes, and the first-run and guided setup flow (runtime/lib/first-run-setup.ts, setup-steps.ts, secrets.ts, channel-setup.ts)

---

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
- [ ] traceability
- [ ] maintainability

<!-- /ANCHOR:review-dimensions -->
## 4. NON-GOALS
No review of .skilled/crates/**, no fixes, and no reporting the two explicitly excluded defects. Review only the five files bound in review-scope-files.txt for the operator-facing CLI UX focus.

---

## 5. STOP CONDITIONS
Stop at legal convergence or after 2 iterations, whichever occurs first. Each iteration must cover its assigned dimension and the operator review focus. Resource-map coverage is skipped because resource-map.md is absent.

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
- P2 (Suggestions): 3
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED
1. Reproducing `bots setup --help` with and without child markers isolated a pre-parser refusal gap; focused reads also compared setup-generated commands with parser verbs.
2. Read-only inspection of secret storage and channel setup paths confirmed their value handling; source order exposed a config-preview disclosure path and a dummy invalid-name invocation confirmed the unhelpful refusal.


---

## 9. WHAT FAILED
1. No review approach failed. Full cross-verb flag and exit-code comparison remains deferred to later coverage.
2. No live keychain or network behavior was exercised; the packet's cycle-level acceptance evidence remains unverified in this read-only review.


---

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### No additional setup-step exit-code mismatch was found in the inspected `setup-steps.ts` mapping. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: No additional setup-step exit-code mismatch was found in the inspected `setup-steps.ts` mapping.
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No secret value is printed by `secret list` or the normal `secret set` confirmation (`.skilled/bin/bots.cjs:2492-2528`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:886-904`). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No secret value is printed by `secret list` or the normal `secret set` confirmation (`.skilled/bin/bots.cjs:2492-2528`, `.skilled/skills/system-skilled-bots/runtime/lib/secrets.ts:886-904`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### No stored WhatsApp token appears in handshake failure output; the URL query is omitted and token copies are redacted (`.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:620-650`). -- RULED OUT (iteration 2, 1 attempt)
- What was tried: No stored WhatsApp token appears in handshake failure output; the URL query is omitted and token copies are redacted (`.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:620-650`).
- Why ruled out: One pass of evidence did not support this direction.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### The sampled setup command strings do not name missing CLI verbs or unsupported subcommands, based on the usage and parser definitions in `.skilled/bin/bots.cjs`. -- RULED OUT (iteration 1, 1 attempt)
- What was tried: The sampled setup command strings do not name missing CLI verbs or unsupported subcommands, based on the usage and parser definitions in `.skilled/bin/bots.cjs`.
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
- The sampled first-run and channel-setup command strings matched the verbs and subcommands accepted by the CLI parser (iteration 1, evidence: `.skilled/bin/bots.cjs:443-545`, `:554-670`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:744-745`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:405`, `:531-543`, `:734`).
- Secret list/set paths do not print stored values; the only sampled value-bearing setup output is the deliberate WhatsApp token handoff, and handshake errors redact it (iteration 2, evidence: `.skilled/bin/bots.cjs:2492-2528`, `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts:301`, `:620-650`).

---

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: traceability
- Focus area: Reconcile the five-file CLI UX review with the packet’s spec and checklist evidence.
- Reason: The iteration cap is reached with traceability protocols partial and two configured dimensions still uncovered.
- Rotation status: correctness and security reviewed; traceability next if extended.
- Blocked/productive carry-forward: source-level secret-path review was productive; no live backend probe was needed.
- Required evidence: packet spec, acceptance rows, checklist records, and exact file/line links.
- Recovery note: this lineage is capped at two iterations; a later extension or parent review must carry the traceability work forward.

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT
[Populated during initialization from the continuity ladder and ripgrep recipes, if any prior work exists]

### Bounded Context Snapshot

Populate during initialization before the first review dimension runs. Keep this pointer-based and scoped to the declared review target:

- Target pointers: review-scope-files.txt binds .skilled/bin/bots.cjs, first-run-setup.ts, setup-steps.ts, secrets.ts, and channel-setup.ts.
- Behavior claims: the CLI UX criteria in the bound operator focus and the scope/requirements in specs/system-skilled-bots/004-continuous-improvement/spec.md.
- Reuse and conventions: cycles.md records cycles 01–03; cycle 04 is the CLI UX pass. Earlier fixes and the two user-listed exclusions are context, not findings.
- Review risks and gaps: resource-map.md is absent. Context retrieval found sibling-lineage prompts and strategies with matching dispatch metadata; these are not evidence about the target implementation.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use this snapshot only to seed review dimensions and final traceability.

---

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
[Alignment checks completed across core and overlay protocols]

| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | partial | 2 | Five-file CLI UX findings reviewed against packet scope; no explicit requirement governs the setup config preview or invalid-secret-name wording. |
| `checklist_evidence` | core | partial | 2 | Acceptance rows remain Unmet; cycle-level suites and validators were not run in this leaf review. |
| `skill_agent` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `agent_cross_runtime` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `feature_catalog_code` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
| `playbook_capability` | overlay | [pending/pass/partial/fail/blocked/notApplicable] | [N] | [details] |
<!-- MACHINE-OWNED: END -->

---

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
[Per-file coverage state table -- populated during initialization from scope discovery]

| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | correctness, security | 2 | 0 P0, 0 P1, 2 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts | correctness, security | 2 | 0 P0, 0 P1, 1 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts | correctness, security | 2 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/secrets.ts | correctness, security | 2 | 0 P0, 0 P1, 0 P2 | reviewed |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts | correctness, security | 2 | 0 P0, 0 P1, 0 P2 | reviewed |
<!-- MACHINE-OWNED: END -->

---

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 2
- Convergence threshold: 0.10
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-luna-1796352779668-mi7o2a, parentSessionId=null, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[from config.crossReference.core], overlay=[from config.crossReference.overlay]
- Started: 2026-12-04T02:59:18Z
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
