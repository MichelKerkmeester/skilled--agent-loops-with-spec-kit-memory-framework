---
title: "Feature Specification: Reap a finished lineage that does not exit"
description: "The fan-out runner ends a lineage process that stopped legally, finished synthesis and wrote its report in this attempt but did not exit, once its artifacts stay unchanged for 120 seconds, and the lineage then succeeds."
trigger_phrases:
  - "finished lineage reap"
  - "lineage does not exit"
  - "lineage_reaped"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Reap a finished lineage that does not exit

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/666-bounded-re-review-build` |
| **Parent Spec** | ../spec.md |
| **Phase** | 6 of 9 |
| **Predecessor** | 005-review-scope-rules |
| **Successor** | 007-doc-drift-severity-rule |
| **Handoff Criteria** | A lineage that finished but hangs frees its slot and counts as succeeded, and nothing short of a validated finish triggers a reap |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 6** of the bounded re-review build.

**Scope Boundary**: The fan-out runner's lineage process wrapper and its dispatch options. The merge, the pool and the stall watchdog do not change.

**Dependencies**:
- Research section 9: the gates a reap must pass and the four test cases

**Deliverables**:
- `lineageReapReadiness` in `fanout-run.cjs`
- A reap path in `runLineageProcess` with a grace window and a SIGKILL fallback
- A `lineage_reaped` warning on the status ledger
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The runner settles a lineage only when its process closes. In audited round 22, lineage `ocgo-2` wrote its report and logged its stop, then did not exit; it was killed by hand 30 minutes later, and the kill turned its findings untrusted with `runner_failed:exit`. The stall watchdog only warns, and the pool's lag ceiling applies only while work is queued.

### Purpose
A lineage that has finished stops holding a slot, and its findings count instead of being thrown away.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
From the research audit of round 22 (read, not re-run here):
ocgo-2: report written, stop logged, process still alive
killed by hand after 30 minutes
merge: runner_failed:exit, findings untrusted
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- `lineageReapReadiness`: complete config, a legal stop and a synthesis row in this attempt, no `synthesis_incomplete` after it, and a report written in this attempt
- `runLineageProcess`: poll the probe, require one signature for the grace window, end the process group, SIGKILL after 10 seconds, report a clean exit with a `reaped` note
- Dispatch wiring and a `lineage_reaped` ledger row on the success path
- Tests for the four research cases, an incomplete config and the SIGKILL fallback

### Out of Scope
- A new runner status: the merge accepts every status other than failed, so a reaped lineage goes through the normal success path
- Treating silence, a stall warning or an idle queue as finished
- Bounding generations: phase 004 does that

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | Modify | Readiness, reap path, dispatch wiring and ledger row |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run-reap.vitest.ts` | Create | Readiness and process cases |
| `.skilled/skills/system-deep-loop/deep-review/feature-catalog/loop-lifecycle/fanout-dispatch.md` | Modify | Describe the reap |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/README.md` | Modify | Test row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | A lineage whose config is complete, whose state log holds a legal stop and a completed synthesis from this attempt, and whose report was written in this attempt is reaped once its artifacts stay unchanged through the grace window, and it succeeds. |
| REQ-002 | An incomplete synthesis, a report or stop from an earlier attempt, an incomplete config or artifacts that keep changing never trigger a reap. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | A reaped lineage still passes every post-exit completion check before it succeeds, and the reap is named on the status ledger. |
| REQ-004 | A reaped child that ignores SIGTERM is killed after 10 seconds so the slot frees. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: A real child that never exits is reaped and resolves as exit 0 with a `reaped` note.
- **SC-002**: A child whose artifacts keep changing runs to its timeout and fails as before.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | A lineage still writing after its synthesis row is cut off | Low | The artifact signature must hold for 120 seconds, and the post-exit checks still run |
| Risk | A stale report or stop from an earlier attempt looks finished | Low | Every check is bound to this attempt's start; tested with both |
| Risk | Polling cost on large lineage folders | Low | One readiness check every 15 seconds; the signature walk runs only once the cheap checks pass |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The probe runs every 15 seconds and walks the lineage folder only after the config, state log and report checks pass.

### Security
- **NFR-S01**: No new file write outside the review packet the run already owns.

### Reliability
- **NFR-R01**: Deterministic: the same inputs give the same output and order.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Config not complete: never ready.
- `synthesis_incomplete` after `synthesis_complete`: not ready.
- Report mtime before the attempt: not ready.
- Terminal row before the attempt: not ready.
- Signature changes inside the window: the window restarts.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 6/25 | One file plus tests and two doc rows |
| Risk | 10/25 | Ends processes; guarded by attempt-bound checks |
| Research | 8/20 | Gates and cases from research section 9 |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None open. The 120-second grace is the research's figure.
<!-- /ANCHOR:questions -->

---
