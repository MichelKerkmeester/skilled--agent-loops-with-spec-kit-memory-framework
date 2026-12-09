---
title: "Feature Specification: Slim the repo rule system"
description: "Phase parent for retiring the REPO RULES.md router and Gate 5, moving the seven action rules into the skills that own the action, and delivering the three reply rules as a session-start card."
trigger_phrases:
  - "repo rule system slimdown"
  - "retire the repo rules router"
  - "reply rule card delivery"
  - "action rules moved into skills"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown"
    last_updated_at: "2026-12-09T10:40:00Z"
    last_updated_by: "claude-opus"
    recent_action: "All three phases complete and strict-validated, uncommitted in worktree 664"
    next_safe_action: "Operator decides whether to commit the worktree and merge it to main"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "repo-rule-slimdown-2026-12-09"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->

# Feature Specification: Slim the repo rule system

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `worktrees/664-repo-rule-slimdown` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | agents-md/repo-rule-operations |
| **Predecessor** | 005-reply-rule-pruning |
| **Successor** | None |
| **Handoff Criteria** | All three children pass `validate.sh --strict` and the parent passes `validate.sh --recursive --strict` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The repo rules reach a session only when the model chooses to read them. Over 174 Claude Code sessions from 2026-11-15 to 2026-12-09, `measure-rule-compliance.py` found the Gate 5 load missing before 19.1% of first writes and the reply rules missing at 55.9% of write-session first replies and 78.8% of read-only ones. The router, its eleven-check corpus checker, a CI workflow and two doctor checks are maintained to keep a load path that is skipped most of the time.

### Purpose
Rules that govern an action travel with the skill that owns the action, the reply rules reach every session through a hook instead of a voluntary read, and the router with its gate is retired.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Move the seven action rules into the skills that own their action, as skill references.
- Deliver the three reply rules as generated cards through the shared `session-prime` hook.
- Retire `REPO RULES.md`, Gate 5 and the router wiring in the checker, the doctor commands and CI.

### Out of Scope
- Rewording the reply rules beyond what the card needs. The measured effects do not single out a clause to cut.
- Consumer repositories already holding a `REPO RULES.md`. Doctor reports the stale router, and removing it there is that operator's step.

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/repo-rules/*.md` | Move | 001-action-rules-to-skills | Seven action rules leave for skill reference folders |
| `.skilled/skills/system-spec-kit/runtime/hooks/claude/session-prime.ts` | Modify | 002-reply-card-delivery | Appends the reply-rule cards to the session brief |
| `REPO RULES.md`, `AGENTS.md` | Delete, Modify | 003-router-retirement | Router removed, Gate 5 removed, Gate 6 rewritten |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-action-rules-to-skills/ | Move seven action rules into owning skills and retarget every pointer | Complete |
| 2 | 002-reply-card-delivery/ | Generate reply-rule cards and inject them at session start | Complete |
| 3 | 003-router-retirement/ | Delete the router and Gate 5, rescope the checker, doctor and CI | Complete |
| 4 | 004-reference-routing-wiring/ | Wire the moved references into their owning skills' routers and docs | Complete |
| 5 | 005-authoring-alignment/ | Align the authoring mode, its command and its playbook with the slimmed system | Complete |
| 6 | 006-root-folder-removal/ | Remove the root repo-rules symlink folder and the doctor extra that linked it | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-action-rules-to-skills | 002-reply-card-delivery | Only the three reply rules remain in `.skilled/repo-rules/` | `ls .skilled/repo-rules/*.md` lists three rules and the README |
| 002-reply-card-delivery | 003-router-retirement | A startup session brief carries the three cards | `session-prime` test passes |
| 003-router-retirement | 004-reference-routing-wiring | The router is gone and the moved references are reachable only through `AGENTS.md` | `verify-router-sync.cjs` reports four orphans |
| 004-reference-routing-wiring | 005-authoring-alignment | A review finds the authoring mode still teaching the pre-slimdown corpus | `check-repo-rules.cjs` 7/7 and the mode docs validate |
| 005-authoring-alignment | 006-root-folder-removal | The operator asks to keep only `.skilled/repo-rules/` | Symlink suites and `check-gate-inputs` pass |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None. The operator chose the related-packet folder and a worktree on 2026-12-09.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
