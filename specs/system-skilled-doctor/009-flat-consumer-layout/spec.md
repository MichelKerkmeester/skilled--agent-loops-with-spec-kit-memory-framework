---
title: "Feature Specification: Flat consumer layout: re-pin stage allow-list and declarative leave-out"
description: "A consumer that vendors Skilled at its repository root cannot stage a re-pin, because the stage copy takes the whole tree root, project folders and .git included. This phased packet narrows the stage copy to the vendored surface, documents the flat layout and later adds a declarative leaveOut expander."
trigger_phrases:
  - "flat consumer layout phase parent spec"
  - "repin stage allow list"
  - "consumer vendors skilled at the repository root"
  - "declarative leaveOut expander"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout"
    last_updated_at: "2026-12-08T08:30:00Z"
    last_updated_by: "orchestrator"
    recent_action: "Phase plan written from the ai-speckit flat-layout research"
    next_safe_action: "Wait for the operator decision, then start phase 001"
    blockers: []
    key_files:
      - ".skilled/commands/doctor/scripts/overlay-engine.cjs"
      - ".skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "plan-009-flat-consumer-layout"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions:
      - "leaveOut belongs upstream, as phase 003 after the Barter leave-out check"
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->

# Feature Specification: Flat consumer layout: re-pin stage allow-list and declarative leave-out

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-08 |
| **Branch** | `main` |
| **Parent Spec** | None, the packet sits at the `system-skilled-doctor` track root |
| **Parent Packet** | system-skilled-doctor |
| **Predecessor** | `007-overlay-framework-root-layout` |
| **Successor** | None |
| **Handoff Criteria** | Each child validates with `validate.sh --strict` and meets its own checks before the next child starts |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`repin --stage` copies the whole live tree root into the stage folder through `copyTreeForStage` (`.skilled/commands/doctor/scripts/overlay-engine.cjs:7475`, called at `:7577`). Today Barter vendors Skilled one level down, under `ai-speckit/skilled/`, so the tree root holds only vendored content. A consumer that vendors Skilled at its repository root would stage `.git`, `specs`, `.worktrees` and every project folder: for ai-speckit that is a 38G `.git` and a 7.3G `specs`. Leaving out whole skills or runtimes also takes hand-kept `remove-root` rows that nothing checks against what a skill or runtime owns.

### Purpose
A consumer can vendor Skilled at its repository root and stage a re-pin that copies only the vendored surface, and a later phase lets it name the skills and runtimes it leaves out.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- **Phase 1.** `repinRun` hands `copyTreeForStage` an allow-list of the vendored surface instead of the tree root, with a flat-root stage test.
- **Phase 2.** The doctor overlay docs, the system-skilled-doctor references and a release note describe the flat layout, then Skilled main is pushed so Barter can pin it.
- **Phase 3.** A `leaveOut` manifest key expanded at manifest load, proven equal to Barter's hand-written removal rows. It starts only after the operator decides it belongs upstream and after Barter's leave-out check exists.

### Out of Scope
- The Barter migration itself. It is planned in ai-speckit at `specs/skilled-barter-overlays/overlay-engine/006-flat-layout-migration/`.
- Any change to how `analyze`, `apply` or `status` read the tree. The research found no other engine path that assumes the overlay folder sits outside the tree.

### Files to Change
This table is an audit summary only. Each child's `plan.md` holds the per-phase detail.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/commands/doctor/scripts/overlay-engine.cjs` | Modify | 001, 003, 004 | Stage allow-list, then the `leaveOut` expander, then the link-target fix |
| `.skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs`, `overlay-engine-fixtures.cjs` | Modify | 001, 003, 004 | Flat-root stage fixture, then expander equality tests, then stage-versus-live link tests |
| `.skilled/commands/doctor/overlay.md`, `.skilled/skills/system-skilled-doctor/**` | Modify | 002, 003, 004 | Docs, playbook, version and changelog |
| `.skilled/changelog/skilled/v4.3.0.0.md` | Modify | 004 | The doctor work in the open root release notes |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-stage-allow-list/ | Runs in Skilled. The stage copies `repin.roots`, `rootFiles`, the top level of every overlay destination, the setting file and the overlay folder without `repin-runs/`. A new test stages a flat root | Complete |
| 2 | 002-docs-and-release/ | Runs in Skilled. Docs and release note for the flat layout, then the push whose commit Barter pins | Complete |
| 3 | 003-leave-out-expander/ | Runs in Skilled after ai-speckit's `overlays/checks/leave-out.cjs` exists. Expands `leaveOut` at manifest load | Pending |
| 4 | 004-alignment-remediation/ | Runs in Skilled. Fixes the alignment findings on phase 1 and 2: the stage copies the in-tree target of each link it copies, the stage wording is narrowed, v1.3.1.1 ships and the v4.3.0.0 notes name the doctor work | Complete |
| 5 | 005-review-remediation/ | Runs in Skilled. Fixes the 13 findings of the overlay-engine deep review: a capture keeps every state field it does not own, the capture token guard tests the file name, the guard and validator P2s are fixed or closed, and the docs name `--guard` and `pre-commit`. A fourth child closes the deep-review self-check stdin bug, adds scenario `SKD-015` and routes staged re-pin requests to the skill | Complete |
| 6 | 006-fresh-review-fixes/ | Runs in Skilled. Fixes the seven engine findings of a fresh review: a marked capture no longer loses text after the block, a re-pin takes a folder upstream turned into a file or link, a person's link and a mode change are no longer lost, a duplicated JSON key is refused, a failed backup prints no dead rollback line, and three commands read the manifest under the lock | In Progress |
| 7 | 007-agents-md-link-target/ | Runs in Skilled. The AGENTS.md check passes a linked runtime copy only when it resolves to this repository's root document, so a link to another repository's AGENTS.md or a dangling link is a finding | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-stage-allow-list | 002-docs-and-release | The doctor overlay tests pass with the new flat-root stage test | `node --test .skilled/commands/doctor/scripts/tests/overlay-engine-repin.test.cjs` reports 0 failures |
| 002-docs-and-release | ai-speckit 006/001 | The release commit is on `origin/main` | `git branch -r --contains <commit>` lists `origin/main` |
| ai-speckit 006/005 | 003-leave-out-expander | The operator chose an upstream expander, and Barter's leave-out check passes | The decision is recorded in 003's spec, and `node overlays/checks/leave-out.cjs` exits 0 in ai-speckit |
| 002-docs-and-release | 004-alignment-remediation | The release commit is on `origin/main`, so the fix ships as a new build. Phase 4 does not wait on phase 3 | `git branch -r --contains af0821c3f0d` lists `origin/main` |
| 004-alignment-remediation | 005-review-remediation | The overlay-engine deep review is recorded with its report, verdict CONDITIONAL. Phase 5 does not wait on phase 3 | `004-alignment-remediation/review/review-report.md` exists and names 4 P1 and 9 P2 findings |
| 006-fresh-review-fixes | 007-agents-md-link-target | None. Phase 7 does not wait on phase 6 | `node --test agents-md-check.test.cjs` passes 46 of 46 in `.skilled/commands/doctor/scripts/tests/` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- Does a declarative `leaveOut` belong upstream at all? Decision: yes, as phase 3 after ai-speckit's leave-out check exists (operator, 2026-12-08).
- Research source: ai-speckit `specs/skilled-barter-overlays/overlay-engine/005-flat-layout-and-leave-out/research/research.md`, sections 4, 6 and 10.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: None, track root
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
