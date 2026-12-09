---
title: "Feature Specification: Phase 3: leave-out-expander"
description: "A consumer that leaves out whole skills or runtimes hand-writes every removal path in remove-root rows, and nothing checks them against what a skill or runtime owns. This phase adds a leaveOut manifest key, expanded at manifest load, whose output must equal Barter's hand-written rows."
trigger_phrases:
  - "leave out expander"
  - "phase 3 leave out expander"
  - "declarative leaveOut manifest key"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: leave-out-expander

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Draft |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 3 |
| **Predecessor** | 002-docs-and-release |
| **Successor** | None |
| **Handoff Criteria** | The expander's output equals Barter's hand-written removal rows for the derivable paths, proven by test |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the Flat consumer layout: re-pin stage allow-list and declarative leave-out specification.

**Scope Boundary**: A `leaveOut` key in the overlay manifest and its expander in `loadManifest`. JSON scrubs and underivable paths stay hand-written.

**Dependencies**:
- The operator decides that `leaveOut` belongs upstream. Until then this phase does not start.
- ai-speckit's `overlays/checks/leave-out.cjs` exists and passes, because its derivation rules are what this expander must match.

**Deliverables**:
- The `leaveOut` key, its expander, tests proving equality with the hand-written rows, and docs.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The engine's planner map has six overlay kinds (`file`, `directory`, `marked-section`, `json-entry`, `skill-root`, `remove-root`), and none of them is a leave-out. Barter therefore hand-writes 62 skill removal paths and 92 runtime removal paths. When upstream adds a file under a left-out skill, nothing adds the path to the row, so the file arrives at the next re-pin.

### Purpose
A consumer names the skills and runtimes it leaves out, and the engine expands the derivable paths into the same rows a hand-written manifest holds.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ sed -n 3394,3401p .skilled/commands/doctor/scripts/overlay-engine.cjs   (Skilled main 0fe32961207)
const PLANNERS = {
  file: planFileOverlay,
  directory: planDirectoryOverlay,
  'marked-section': planMarkedSectionOverlay,
  'json-entry': planJsonOverlay,
  'skill-root': planSkillRootOverlay,
  'remove-root': planRemoveRootOverlay,
};

$ jq -r --arg id <row> '.overlays[] | select(.id==$id) | .paths | length' overlays/overlay-manifest.json   (ai-speckit)
barter-dropped-skills-removal 62
barter-dropped-runtimes-removal 92
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add a `leaveOut` manifest key naming skill ids and runtime slugs, each runtime with its mode names, because `cli-mistral-vibe` and `cli-deepseek-harness` do not follow from `vibe` and `dsh`.
- Expand it in `loadManifest` into `remove-root` rows, `repin.exclude` entries and `repin.runtimeFolders`, so `analyze`, the re-pin and `regenerate` ownership all see the same rows.
- Test that the expansion of Barter's leave-out equals the derivable part of its hand-written rows: 81 of 92 runtime paths and 20 of 62 skill paths, per the research.
- Document the key and what it cannot derive.

### Out of Scope
- JSON scrubs. Each needs a file-specific `path` and `identityKey`, and Barter's agent-registry scrub removes agents that are not dropped skill ids.
- The 29 skill paths and 3 feature-catalog pages that do not derive, such as Codex and Pi prompt mirrors. They stay hand-written.
- Expanding at plan time. The next re-pin would copy back what the rows delete.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | `leaveOut` validation and expansion in `loadManifest` |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-remove-items.test.cjs` | Modify | Equality tests against hand-written rows |
| `.skilled/commands/doctor/overlay.md`, `.skilled/skills/system-skilled-doctor/references/overlays.md` | Modify | The key and its limits |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The expansion equals the hand-written rows for the derivable paths | A test loads a fixture copy of Barter's leave-out and asserts set equality with the derivable subset of its two removal rows |
| REQ-002 | A manifest without `leaveOut` loads exactly as before | Every existing doctor overlay test passes unchanged |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | An unknown skill id or runtime slug is refused at load | A test with a misspelled id gets a refusal naming the id and the manifest |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The doctor overlay suite reports 0 failures with the new equality and refusal tests.
- **SC-002**: In ai-speckit, after a re-pin onto this phase's commit and a switch to `leaveOut`, `overlay-engine.cjs status` prints `RESULT: PASSED` and `overlays/checks/leave-out.cjs` exits 0.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The operator's decision that `leaveOut` belongs upstream | High: the phase does not start without it | Barter's check covers the durability need on its own until then |
| Risk | The expander and Barter's check derive different sets | Med | Port the check's derivation rules, then assert equality on the same fixture in both repositories |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Does `leaveOut` belong upstream at all, given that about half of the removal paths cannot derive? Decision: yes, as a planned phase after ai-speckit's leave-out check exists (operator, 2026-12-08, "Plan the upstream key too").
<!-- /ANCHOR:questions -->

---
