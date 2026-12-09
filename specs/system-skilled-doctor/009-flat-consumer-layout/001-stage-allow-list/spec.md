---
title: "Feature Specification: Phase 1: stage-allow-list"
description: "repin --stage copies the whole tree root, so a consumer that vendors Skilled at its repository root would stage .git and every project folder. This phase makes the stage copy an allow-list of the vendored surface and adds a flat-root stage test."
trigger_phrases:
  - "stage allow list"
  - "phase 1 stage allow list"
  - "copyTreeForStage allow list"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: stage-allow-list

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P0 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-docs-and-release |
| **Handoff Criteria** | The doctor overlay tests pass, the new flat-root stage test included |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the Flat consumer layout: re-pin stage allow-list and declarative leave-out specification.

**Scope Boundary**: `repinRun`'s stage copy in `overlay-engine.cjs` and its tests. No other engine mode changes.

**Dependencies**:
- None. This is the one upstream change the flat layout cannot work around.

**Deliverables**:
- A stage copy limited to the vendored surface, and a test that stages a flat root.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`copyTreeForStage(source, destination, lockPath)` walks the whole source and skips only the live lock file and `.env` files, and `repinRun` passes the live tree root as the source. When the overlay folder sits inside the tree, the stage root is the stage folder itself. So a consumer whose tree root is its repository root stages `.git`, `specs`, `.worktrees`, `tests` and every other project folder, although the re-pin reads none of them.

### Purpose
A staged re-pin copies only what the re-pin reads, so it costs the same at a flat repository root as in today's nested layout.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -n "copyTreeForStage(" .skilled/commands/doctor/scripts/overlay-engine.cjs   (Skilled main 0fe32961207)
7475:function copyTreeForStage(source, destination, lockPath) {
7577:    let skipped = copyTreeForStage(liveCtx.root, stagedRoot, liveCtx.lockPath);
7579:      skipped += copyTreeForStage(liveCtx.overlayRoot, path.join(stageDir, path.basename(liveCtx.overlayRoot)), liveCtx.lockPath);

$ jq -r '.overlays[] | select(.destination=="opencode.json") | .id' overlays/overlay-manifest.json   (ai-speckit)
opencode-default-model
```
The second command shows why the allow-list needs overlay destinations as well as `repin.roots` and `rootFiles`: Barter's `repin` block names `.claude`, `.codex`, `.opencode`, `.pi` and the root files `AGENTS.md`, `REPO RULES.md` and `.utcp_config.json`, and `opencode.json` is in neither.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Build the stage allow-list in `repinRun` from `repinSettings(manifest, ctx).roots`, `rootFiles`, the top-level entry of every overlay destination, remove-root path and layout link, the setting file `.skilled-overlays.json` and the overlay folder without `repin-runs/`.
- Recreate by kind only, a folder as an empty folder, each top-level entry upstream changed that the allow-list leaves out, because `notCopiedChanges` asks only whether the tree holds a real entry there. Added during build, after T002 found that reader.
- Copy each allow-listed entry through the existing `copyTreeForStage`, so symlinks stay byte-faithful and `.env` files stay out.
- Skip the overlay folder's `repin-runs/` in both the in-tree and the out-of-tree branch, once T002 confirms the re-pin never reads a past run record. In ai-speckit, `repin-runs/` is 749M of the 761M overlay folder.
- Add a test that stages a tree whose root also holds a `.git` folder, a `specs/` folder and an overlay folder inside the tree, and asserts the stage holds only the allow-listed entries.

### Out of Scope
- Filtering the stage by `repin.exclude`. Excluded paths still hold destinations that `analyze` classifies.
- A new manifest key for the stage roots. `repinSettings` already defines the vendored surface.
- Any change to the out-of-tree branch's second copy (`:7579`) beyond skipping `repin-runs/`. It already copies only the overlay folder.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | `repinRun` copies an allow-list into the stage |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` | Modify | Flat-root stage test |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A staged re-pin at a flat root copies no project folder | The new test stages a root holding `.git/` and `specs/`, and neither appears under the stage folder |
| REQ-002 | A staged re-pin still copies every path the re-pin reads | In the new test, a staged run and a live run on two identical fixtures report the same `notCopied`, `rootFiles`, `upstreamLost`, `copy` and `delete`, with an overlay whose destination is a root file outside `rootFiles` |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | The nested and out-of-tree layouts keep working | Every existing test in `overlay-engine-repin.test.cjs` passes unchanged |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-*.test.cjs` reports 0 failures, the new flat-root test included.
- **SC-002**: The new test fails on the current `repinRun`, because `.git/` and `specs/` appear in the stage.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Risk | A path the re-pin reads is left out of the allow-list, so a staged run reports a missing file the live tree has | High | Derive the list from the manifest rather than a fixed set, and assert the staged report equals the unstaged one |
| Dependency | Layout links and `regenerate` outputs whose top level is outside the roots | Med | The test fixture includes one of each, and the plan reads `repinUnderLock` for every path it opens before the change |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- Do layout links or `regenerate` outputs ever reach a top-level entry that no overlay destination names? Barter's do not, but the allow-list should include their top level too if `repinUnderLock` reads them.
<!-- /ANCHOR:questions -->

---
