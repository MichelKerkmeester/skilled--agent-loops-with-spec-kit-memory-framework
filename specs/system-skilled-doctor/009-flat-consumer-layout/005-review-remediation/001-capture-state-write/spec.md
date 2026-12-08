---
title: "Feature Specification: Phase 1: capture-state-write"
description: "apply --capture rewrites sync-state.json from a five-field literal, so it drops the recorded setKeyOnItem keys and a pending regeneration. A capture after a failed regenerate step turns a failing REGEN status into RESULT: PASSED and leaves the generated surfaces stale."
trigger_phrases:
  - "capture state write"
  - "phase 1 capture state write"
  - "capture drops keys regeneratePending"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: capture-state-write

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 4 |
| **Predecessor** | None |
| **Successor** | 002-capture-guard-and-validators |
| **Handoff Criteria** | Both new capture state tests pass, both fail on the engine before the fix, and the overlay suite prints `fail 0` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the review remediation for the overlay-engine deep review.

**Scope Boundary**: The state write at the end of `captureUnderLock` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:6179-6185`) and two regression tests. Findings R1-P1-001, R6-P1-001 and R2-REFINE-001 of `../../004-alignment-remediation/review/review-report.md`.

**Dependencies**:
- None. This phase changes one call site and needs no other phase.

**Deliverables**:
- The capture state write keeps the loaded state, plus one sync test for `keys` and one ux test for `regeneratePending`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`captureUnderLock` writes `sync-state.json` with only `pin`, `files`, `links`, `items` and `sets`, so a capture erases the `keys` record and the `regeneratePending` flag. With `keys` gone, the next apply re-records a still-set key with `added: false`, so a later drop of that `setKeyOnItem` can never delete it. With the flag gone, `status` passes and `apply` skips the regenerate steps and `verifyGenerated`, so stale generated surfaces go unreported. Both break `references/overlays.md:75` and `:490`.

### Purpose
A capture changes only the captured destination's hash in the state file, and the pin when no state existed, and every other field `loadState` reads survives it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ node --test scratch/capture-state-repro.test.cjs   (createSyncFixture with one regenerate step; after apply, the state file gets a keys record and regeneratePending true; guarded.txt is hand-edited, then captured; engine at 810f29a2818)
BEFORE fields=schemaVersion,pin,files,sets,keys,regeneratePending
STATUS BEFORE code=1 REGEN    pending: rebuild | RESULT: FAILED
CAPTURE code=0 captured guarded.txt
AFTER fields=schemaVersion,pin,files,sets
STATUS AFTER code=0 RESULT: PASSED
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Change the capture state write to spread the loaded state and override only `files` and `pin`.
- Add a sync test: an apply records a `setKeyOnItem` key with `added: true`, a capture of another destination follows, and the record survives unchanged.
- Add a ux test: a regenerate step fails, a capture follows, and `status` still prints `REGEN    pending:` and fails, and the next apply reruns the step.
- Close R2-REFINE-001 by confirming the reference still states the invariant the fixed code now keeps.

### Out of Scope
- A doc change for `--capture`. The review found the docs correct and the code wrong, so R2-REFINE-001 closes with the code fix.
- Any other `writeStateIfChanged` call site. The two apply sites already pass `stateAfterWrites`, which carries every field.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | `captureUnderLock` state write keeps the loaded state |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-sync.test.cjs` | Modify | The capture keeps a recorded `setKeyOnItem` key |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-ux.test.cjs` | Modify | The capture keeps a pending regeneration |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A capture keeps the `keys` record | The new sync test finds the same `keys` record, with `added: true`, before and after `apply --capture`. It fails on the engine at `810f29a2818` |
| REQ-002 | A capture keeps `regeneratePending` | The new ux test sees `REGEN    pending:` and exit 1 from `status` after the capture, and the next apply runs the step. It fails on the engine at `810f29a2818` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A capture still records the captured hash and the pin as before | The existing capture tests in the overlay suite pass unchanged |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs .skilled/commands/doctor/scripts/tests/doctor-overlay-contract.test.cjs` prints `tests 592`, `fail 0`.
- **SC-002**: Run on the unchanged engine, before the fix, the two new tests print `fail 2`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `writeStateIfChanged` builds its body from named fields only | A spread passes `schemaVersion`, `loadedVersion` and `exists` too | Low. The writer ignores them (`overlay-engine.cjs:988-1022`), so the written bytes carry only fields it names |
| Risk | A capture on a tree with no state file | Med | The override keeps `pin: state.exists ? state.pin : manifest.pin.commit`, and the existing first-capture tests guard it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Does R2-REFINE-001 need a doc change? Decision: no. The review says the docs are correct, so the code fix closes it.
<!-- /ANCHOR:questions -->

---
