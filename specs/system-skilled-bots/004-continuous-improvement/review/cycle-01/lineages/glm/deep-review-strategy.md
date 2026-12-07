---
title: Deep Review Strategy - fanout-glm-1796339596530-y6lz3k
description: Review session tracking for the glm lineage of cycle-01 over the system-skilled-bots bots CLI and runtime logic.
trigger_phrases:
  - "deep review strategy"
  - "review dimension tracking"
importance_tier: normal
contextType: planning
version: 1.11.1.0
---

# Deep Review Strategy - Session Tracking

## 1. REVIEW CHARTER

- Target: system-skilled-bots runtime logic and the bots CLI front door (files target)
- Scope files: .skilled/bin/bots.cjs; .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts; request-drain.ts; request-record.ts; first-run-setup.ts; setup-steps.ts
- Dimensions: correctness, security, traceability, maintainability
- Stop conditions: stopPolicy=max-iterations at 3 iterations; convergence (ratio < 0.1) treated as telemetry before the cap
- Operator review focus: defects in the bots CLI and the runtime logic it calls — verb/option parsing in bots.cjs, per-verb lazy module loading, the empty-drain fast path, exit codes per outcome, request enqueue/claim/drain, first-run setup steps with undo records. Defects only, tied to file:line. No style findings.
- Session lineage: sessionId=fanout-glm-1796339596530-y6lz3k, parentSessionId=2026-12-03T23:12:24Z, generation=1, lineageMode=new

## 2. TOPIC

Review: system-skilled-bots runtime logic and the bots CLI front door: .skilled/bin/bots.cjs, runtime/lib/request-queue.ts, runtime/lib/request-drain.ts, runtime/lib/request-record.ts, runtime/lib/first-run-setup.ts, runtime/lib/setup-steps.ts

<!-- ANCHOR:review-dimensions -->
## 3. REVIEW DIMENSIONS (remaining)
[All dimensions complete]

<!-- /ANCHOR:review-dimensions -->
<!-- iteration-2 leaf update (outside machine anchors): the security line below moves to completed when the reducer refreshes -->
- [x] security (iteration 2, leaf-marked; reducer owns the canonical anchors)
## 4. NON-GOALS

- Style, naming, or formatting findings (operator focus excludes them)
- Files outside the six scope files, except as read-only traceability context
- Modifying any review target; this loop reports only

## 5. STOP CONDITIONS

- maxIterations reached (3) with stopReason maxIterationsReached recorded at terminal gates
- No pause sentinel is honored mid-iteration; the lineage is autonomous

<!-- ANCHOR:completed-dimensions -->
## 6. COMPLETED DIMENSIONS
- [x] correctness
- [x] security
- [x] traceability
- [x] maintainability

<!-- /ANCHOR:completed-dimensions -->
<!-- ANCHOR:running-findings -->
## 7. RUNNING FINDINGS
- P0 (Blockers): 0
- P1 (Required): 0
- P2 (Suggestions): 4
- Resolved: 0

<!-- /ANCHOR:running-findings -->
## 8. WHAT WORKED

- Direct full-file reads of the three queue modules: the claim/enqueue/drain invariants were provable from the code alone, no search needed (iteration 1)
- Equivalence reasoning for the empty-drain fast path (resolve-env identity between bots.cjs:863 and request-drain.ts:346) resolved the focus item without a test run (iteration 1)

## 9. WHAT FAILED

- [Approach]: [Why it failed] (iteration N) — none yet; no approach failed

## 9b. FIRST-RUN SETUP NOTE

Setup files (first-run-setup.ts, setup-steps.ts) reviewed in iteration 2 (security): zero findings, four candidates ruled out with citations. The channel-busy message-prefix coupling (setup-steps.ts:258) and the files-undo trimming lifecycle (first-run-setup.ts:1185) carry to iteration 3 (maintainability).

<!-- ANCHOR:exhausted-approaches -->
## 10. EXHAUSTED APPROACHES (do not retry)
### **`bots setup` write forms running inside a bot run (candidate P1)** -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **`bots setup` write forms running inside a bot run (candidate P1)**
- Why ruled out: disproven: `setupBarRefusal` refuses any bot child's setup before the parser runs ([SOURCE: .skilled/bin/bots.cjs:1888]); the guard the candidate expected exists at the bar layer.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **`intake listen --port` accepting privileged ports (1–1023)** -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **`intake listen --port` accepting privileged ports (1–1023)**
- Why ruled out: ruled out as a finding: the CLI's refusal text matches its behavior ("a port from 1 to 65535", bots.cjs:636), and `INTAKE_PORT_MIN` (bots.cjs:210) is documented as the floor for *installed* intakes, the `schedule install` path; accepting a low port for a foreground listener matches its stated contract, so this is not a defect on the evidence read.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Double-dispatch race between rival drains** -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Double-dispatch race between rival drains**
- Why ruled out: disproven: sidecar `wx` + single winning rename (request-queue.ts:385-421); a loser only removes a sidecar whose pid is dead or absent.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Duplicate suppression holes in enqueue** -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **Duplicate suppression holes in enqueue**
- Why ruled out: the seen marker is written before the inbox rename ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts:162]); the marker-before-rename crash window loses an event by design rather than running it twice.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Grant-id path traversal via `bots grants revoke`** -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **Grant-id path traversal via `bots grants revoke`**
- Why ruled out: disproven: grantIdParts validation precedes unlink ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts:518]).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Packet pointer mismatch as a path-traversal or resolution defect** -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **Packet pointer mismatch as a path-traversal or resolution defect**
- Why ruled out: the pointer is continuity metadata read by the save workflow, not a code path; recorded as part of finding 2's evidence, not a separate defect.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Secret values on the process table** -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **Secret values on the process table**
- Why ruled out: disproven: values enter only via prompt/pipe; argv carries names.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **SETUP_EXIT / EXIT_CODES drift** -- RULED OUT (iteration 3, 1 attempt)
- What was tried: **SETUP_EXIT / EXIT_CODES drift**
- Why ruled out: disproven: the two tables agree on the shared semantics (0 done/completed, 1 failure, 4 refusal/needs-tty, 5 waiting/awaiting-decision); no verb exits outside both tables.
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **State-root mismatch between fast path and drain** -- RULED OUT (iteration 1, 1 attempt)
- What was tried: **State-root mismatch between fast path and drain**
- Why ruled out: disproven: both resolve under `resolveEnv` (request-drain.ts:346, bots.cjs:863).
- Reopen when: a later iteration carries evidence that contradicts that pass.

### **Traversal or symlink escape via setup.json FileUndo paths** -- RULED OUT (iteration 2, 1 attempt)
- What was tried: **Traversal or symlink escape via setup.json FileUndo paths**
- Why ruled out: disproven: checkoutFile's two-shape allowlist plus per-segment symlink lstat ([SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts:247]), and removal deletes only after a sha256 match.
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

- Empty-drain fast path state-root mismatch: disproven by direct read — both sides resolve context under resolveEnv (iteration 1, evidence: request-drain.ts:346 vs bots.cjs:863)
- Claim double-dispatch race: disproven — owner sidecar wx + single winning rename; loser only removes a dead/absent owner's sidecar (iteration 1, evidence: request-queue.ts:385-421)
- intake listen low-port acceptance: matches its stated contract and message; INTAKE_PORT_MIN documents the installed-intake floor only (iteration 1, evidence: bots.cjs:210, 636)
- setup write forms inside a bot run: disproven — setupBarRefusal refuses bot children pre-parse (iteration 2, evidence: bots.cjs:1888)
- grant-id traversal via grants revoke: disproven — grantIdParts validation precedes unlink (iteration 2, evidence: state-root.ts:517)
- traversal/symlink escape via setup.json FileUndo paths: disproven — checkoutFile two-shape allowlist + per-segment symlink lstat + sha256-gated delete (iteration 2, evidence: first-run-setup.ts:234)
- secret values on the process table: disproven — values enter via prompt/pipe only; argv carries names (iteration 2, evidence: bots.cjs secretVerb)

<!-- ANCHOR:next-focus -->
## 12. NEXT FOCUS
- Dimension: none — the cap (3 iterations) is reached; the stop gate and synthesis follow.
- Focus area: for any successor review: the unreviewed bots.cjs verb bodies listed under Deferred Items, and remediation of findings GLM-I1-P2-001/002 and GLM-I3-P2-003/004.
- Reason: stopPolicy max-iterations; convergence before the cap was telemetry only, per the dispatch.
- Rotation status: correctness, security, traceability and maintainability each received review coverage; the run closes at the cap.
- Blocked/productive carry-forward: none blocked.
- Required evidence: complete (protocol results recorded above).

<!-- /ANCHOR:next-focus -->
## 13. KNOWN CONTEXT

### Bounded Context Snapshot

- Target pointers: .skilled/bin/bots.cjs (CLI front door, verb/option parsing, lazy per-verb module loading, exit codes); runtime/lib/request-queue.ts (enqueue/claim); request-drain.ts (drain + empty-drain fast path added this week); request-record.ts (request records); first-run-setup.ts + setup-steps.ts (first-run setup with undo records).
- Behavior claims: the bots CLI dispatches per-verb to lazily loaded modules, drains a request queue, and exits with per-outcome codes; setup steps record undo entries.
- Review risks and gaps: the empty-drain fast path is the newest code and least exercised; cross-check exit-code claims against the spec packet docs in specs/system-skilled-bots/004-continuous-improvement (spec.md, tasks.md, implementation-summary.md) as traceability context only.
- resource-map.md not present; skipping coverage gate.

## 14. CROSS-REFERENCE STATUS
<!-- MACHINE-OWNED: START -->
| Protocol | Level | Status | Iteration | Notes |
|----------|-------|--------|-----------|-------|
| `spec_code` | core | notApplicable | 3 | governing spec is an unfilled scaffold (spec.md:83 REQ-001 placeholder); no spec claim names the reviewed files; gap recorded as finding GLM-I3-P2-004 |
| `checklist_evidence` | core | notApplicable | 3 | acceptance checklist holds one placeholder row AC-001, Unmet, no verification (acceptance-criteria.md:56); nothing to evidence against |
| `skill_agent` | overlay | pending | - | no skill/agent surface inside the declared file scope |
| `agent_cross_runtime` | overlay | pending | - | not run; no mirror inside declared scope |
| `feature_catalog_code` | overlay | pending | - | not run; no catalog in scope |
| `playbook_capability` | overlay | pending | - | not run; no playbook in scope |
<!-- MACHINE-OWNED: END -->

## 15. FILES UNDER REVIEW
<!-- MACHINE-OWNED: START -->
| File | Dimensions Reviewed | Last Iteration | Findings | Status |
|------|-------------------|----------------|----------|--------|
| .skilled/bin/bots.cjs | D1 | 1 | 0 P0, 0 P1, 1 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts | D1 | 1 | 0 P0, 0 P1, 0 P2 | complete |
| .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts | D1 | 1 | 0 P0, 0 P1, 1 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts | D1 | 1 | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts | D2 | 2 | 0 P0, 0 P1, 0 P2 | partial |
| .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts | D2 | 2 | 0 P0, 0 P1, 0 P2 | partial |
<!-- MACHINE-OWNED: END -->

## 16. REVIEW BOUNDARIES
<!-- MACHINE-OWNED: START -->
- Max iterations: 3
- Convergence threshold: 0.1
- Rolling STOP threshold: 0.08
- No-progress threshold: 0.05
- Coverage stabilization passes required: 1
- Session lineage: sessionId=fanout-glm-1796339596530-y6lz3k, parentSessionId=2026-12-03T23:12:24Z, generation=1, lineageMode=new
- Findings registry: `deep-review-findings-registry.json`
- Release-readiness states: in-progress | converged | release-blocking
- Per-iteration budget: 24 tool calls, 10 minutes
- Severity threshold: P2
- Review target type: files
- Cross-reference checks: core=[spec_code, checklist_evidence], overlay=[skill_agent, agent_cross_runtime, feature_catalog_code, playbook_capability]
- Started: 2026-12-03T23:15:03Z
<!-- MACHINE-OWNED: END -->
