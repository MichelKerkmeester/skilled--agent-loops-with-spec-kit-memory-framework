---
title: "Feature Specification: Deprecate and delete the cli-classifier skill everywhere, and rename the cli-external-orchestration hub and spec track to system-cli-orchestration"
description: "Remove the cli-classifier skill, its Jev integrations and every mention of it, and rename the cli-external-orchestration hub and its spec track to system-cli-orchestration."
trigger_phrases:
  - "classifier removal and hub rename phase parent spec"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/dispatch-surface-maintenance/006-classifier-removal-and-hub-rename"
    last_updated_at: "2026-04-11T00:00:00Z"
    last_updated_by: "template-author"
    recent_action: "Phase parent created, child phases own continuity"
    next_safe_action: "Plan or resume a child phase folder"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "template-session"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->
<!-- CONTENT DISCIPLINE: PHASE PARENT
  FORBIDDEN content (do NOT author at phase-parent level):
    - merge/migration/consolidation narratives (consolidate*, merged from, renamed from, collapsed, X→Y, reorganization history)
    - migrated from, ported from, originally in
    - heavy docs: plan.md, tasks.md, decision-record.md, implementation-summary.md — these belong in child phase folders only
  REQUIRED content (MUST author at phase-parent level):
    - Root purpose: what problem does this entire phased decomposition solve?
    - Sub-phase list: which child phase folders exist and what each one does
    - What needs done: the high-level outcome the phases work toward
-->

# Feature Specification: Deprecate and delete the cli-classifier skill everywhere, and rename the cli-external-orchestration hub and spec track to system-cli-orchestration

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/674-cli-hub-rename` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | scaffold/006-classifier-removal-and-hub-rename |
| **Predecessor** | None |
| **Successor** | None |
| **Handoff Criteria** | Every child phase passes strict validation and the phase 004 gates pass on main |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator is retiring the cli-classifier skill, the hub that drove Typesafe's Jev classifier for judgment calls. Its features are wired into hooks on six runtimes, the skill advisor, the deep-loop fan-out scorer, the sk-doc citation-drift check, the CLI dispatch guards, compiled routing and thousands of spec and changelog lines. Leaving any of it behind keeps dead switches, dead tests and routing to a skill that no longer exists. The operator also wants the external CLI hub named `system-cli-orchestration`, in line with the other `system-*` hubs, and the spec track renamed to match.

### Purpose
After this program no tracked file names cli-classifier, cli-jev, Jev or the classifier-backed hooks, and the CLI hub and its spec track are named system-cli-orchestration everywhere.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Delete the cli-classifier skill, its runtime links, compiled-routing bundle and changelog tree, and the `specs/cli-classifier/` track.
- Remove every live integration: the classifier injection-screen hooks, the cite-drift classifier arm, the deep-loop fan-out Jev arm, the advisor family and tests, the CLI dispatch guards and the env switches.
- Rename `.skilled/skills/cli-external-orchestration/` to `.skilled/skills/system-cli-orchestration/`, every runtime link to it, and every textual mention.
- Rename `specs/cli-external-orchestration/` to `specs/system-cli-orchestration/`.
- Scrub classifier mentions from history: other packets, archived specs and past changelogs.
- Rebuild the advisor skill graph and database, compiled routing, the trigger index and runtime mirrors.

### Out of Scope
- Pi's own native classifier model surface documented in cli-pi, which is Pi's feature and not the cli-classifier skill. It is listed as an open question.
- Vendored third-party source under `specs/**/context/`, where the string `jev` is unrelated code.
- The uncommitted model-roster edits on main, which belong to another lane.

### Files to Change
[Summary table of files touched across all phases — for audit trail only; per-phase detail lives in each child's plan.md]

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/cli-classifier/` | Delete | 001 | The skill itself |
| `.skilled/hooks/classifier-injection-screen/` and runtime adapters | Delete | 001 | Classifier-backed hook on every runtime |
| `.skilled/skills/cli-external-orchestration/` | Rename | 002 | Becomes `system-cli-orchestration` |
| `specs/cli-external-orchestration/` | Rename | 002 | Becomes `specs/system-cli-orchestration` |
| `specs/**`, `**/changelog/**` | Modify | 003 | Classifier mentions removed |
| Advisor graph, compiled routing, trigger index | Regenerate | 004 | Rebuilt from the new tree |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-classifier-live-removal/ | Delete the skill and every live code, hook, config and test integration | Complete |
| 2 | 002-hub-and-track-rename/ | Rename the hub folder, runtime links, spec track and every mention | Complete |
| 3 | 003-classifier-history-scrub/ | Remove classifier mentions from specs and changelogs with a DeepSeek worker swarm | Complete |
| 4 | 004-rebuild-and-verify/ | Rebuild advisor DB, routing and indexes, run the test gates | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-classifier-live-removal | 002-hub-and-track-rename | No live file outside specs and changelogs names the classifier | `rg` over the live tree returns no hit |
| 002-hub-and-track-rename | 003-classifier-history-scrub | No tracked path or text names cli-external-orchestration | `rg -l cli-external-orchestration` returns nothing |
| 003-classifier-history-scrub | 004-rebuild-and-verify | No tracked file names the classifier | the phase 003 sweep returns nothing |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- Answered 2026-12-11 by the operator: the classifier removal reaches "Everything, history too", and the spec track is renamed with the hub ("Rename track too").
- Should cli-pi's "Classifier Calls" section, which documents Pi's own classifier models rather than the cli-classifier skill, also go?
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
