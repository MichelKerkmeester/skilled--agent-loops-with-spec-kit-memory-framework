---
title: "Feature Specification: Phase 1: classifier-live-removal"
description: "Delete the cli-classifier skill and every live code, hook, config and test integration that called Typesafe's Jev classifier."
trigger_phrases:
  - "classifier live removal"
  - "phase 1 classifier live removal"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: classifier-live-removal

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/674-cli-hub-rename` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 4 |
| **Predecessor** | None |
| **Successor** | 002-hub-and-track-rename |
| **Handoff Criteria** | No tracked file outside specs/ and changelog folders names the classifier, and the touched test suites pass |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the classifier removal and hub rename program.

**Scope Boundary**: Live code, hooks, runtime configs, registries, tests and live docs. Spec history and changelogs belong to phase 003.

**Dependencies**:
- None. This phase runs first so the rename in phase 002 does not move code that is about to be deleted.

**Deliverables**:
- The cli-classifier skill, its runtime links, compiled-routing bundle and changelog tree deleted
- The classifier injection-screen hook removed from Claude Code, Devin, Vibe, DSH, OpenCode and Pi
- Jev arms removed from the citation drift scan, the deep-loop fan-out scorer and the CLI dispatch guards
- Live docs, env templates and registries no longer name the classifier
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The cli-classifier skill is being retired, but its Jev integrations are wired into six runtimes' hooks, three scripts, the dispatch guards, compiled routing, the advisor and dozens of live docs. Deleting only the skill folder would leave hooks pointing at missing adapters and tests importing deleted modules.

### Purpose
No live file names the classifier, and every remaining feature works as it did without it.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git grep -l -i -E 'cli-classifier|cli-jev|\bjev|jev\b|JEV_|classifier-injection|classifier-cite-drift|injection[ -_]screen|INJECTION_SCREEN|typesafe' -- ':!specs/**' ':!**/changelog/**' | wc -l
113   (after deleting the skill, hook and adapter trees, before editing the rest)
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Delete the skill tree, the hook tree, the runtime adapters and links, and the compiled-routing classifier bundle
- Remove the hook registrations from the hook registry and regenerate the runtime settings
- Strip the Jev arms from the citation drift scan, the fan-out scorer and the dispatch guards, with their tests
- Remove the Jev env switches and every live doc mention

### Out of Scope
- Spec packets and changelogs - phase 003 scrubs history
- Regenerated indexes and the advisor graph - phase 004 rebuilds them after the rename
- Pi's own native classifier model surface in cli-pi - it is Pi's feature, not this skill

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| .skilled/skills/cli-classifier/ | Delete | The retired skill |
| .skilled/hooks/classifier-injection-screen/ | Delete | The classifier-backed hook and its runtime adapters |
| .skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs | Modify | Census only, no Jev arm or advisory |
| .skilled/skills/system-deep-loop/runtime/scripts/score-fanout-pairs.cjs | Modify | Census only, no Jev arm |
| .skilled/hooks/cli-dispatch/lib/ | Modify | No Jev dispatch shapes or rules |
| .skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/hook-registry.json | Modify | No injection-screen entry |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | No live file names the classifier | The measured `git grep` returns 0 files outside the generated indexes phase 004 rebuilds |
| REQ-002 | Every touched test suite passes | The suites named in tasks.md pass, or fail only where the same suite fails on main |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Runtime hook settings match the registry | `sync-hook-registrations.cjs --check` exits 0 |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The live grep returns only generated index files
- **SC-002**: The citation drift census still prints its totals line
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | DeepSeek Flash workers for the script surgery | A worker could edit outside its files | Every brief names its files; the diff is checked per worker |
| Risk | A removed export is still imported elsewhere | High | Run each touched suite and grep for the removed names |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---
