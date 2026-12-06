---
title: "Feature Specification: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0"
description: "Bring the Aside browser mode and the browser hub routing in line with Aside 2.0, in three phases."
trigger_phrases:
  - "aside 2 0 alignment phase parent spec"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment"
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

# Feature Specification: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-06 |
| **Branch** | `worktrees/658-aside-2-0-alignment` |
| **Parent Spec** | None |
| **Parent Packet** | scaffold/002-aside-2-0-alignment |
| **Predecessor** | `001-mcp-browser-use-hub` |
| **Successor** | None |
| **Handoff Criteria** | All three phase children validate strictly and their acceptance rows are met |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Aside 2.0 shipped on 2026-12-04 and the installed CLI is 2.26.1206.512. The Skilled mode `mcp-aside-devtools` still teaches build 1.26.626.1517, so an agent that follows it uses a removed flag, obeys a rule the new build reverses, and is told that capabilities which now work are gaps. The browser hub also ranks Aside second, and the operator decided on 2026-12-06 that it comes first.

### Purpose
The Aside mode, its catalog and playbook, and the hub routing all describe and prefer Aside as it works on 2.26.1206.512.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The Aside mode packet: its skill file, references, scripts, examples, catalog, playbook and changelog.
- The browser hub routing: order, fallback and Aside signals.

### Out of Scope
- The Chrome DevTools and Bladebro mode packets, apart from their rank in the hub.
- A second Code Mode manual for the memory server.
- Live benchmark reports for the new scenarios.

### Files to Change
[Summary table of files touched across all phases — for audit trail only; per-phase detail lives in each child's plan.md]

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/` core files | Modify/Create | 001 | Mode at 2.0.0.0 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/`, `manual-testing-playbook/` | Modify/Create | 002 | Catalog and playbook for v2 |
| `.skilled/skills/mcp-browser-use/` hub files and the mode `ROUTER.md` | Modify | 003 | Aside-first routing |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-aside-mode-v2-refresh/ | Mode core files against the v2 help and probes | Complete |
| 2 | 002-aside-catalog-and-playbook-v2/ | Feature catalog and manual testing playbook | Complete |
| 3 | 003-hub-routing-aside-first/ | Hub order, fallback and signals | Complete |
| 4 | 004-alignment-findings-remediation/ | Both alignment reports fixed, 80 findings over the hub and its modes | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-aside-mode-v2-refresh | 002-aside-catalog-and-playbook-v2 | Mode at 2.0.0.0 and the doctor passes | `validate.sh --strict` on the child and the doctor run |
| 002-aside-catalog-and-playbook-v2 | 003-hub-routing-aside-first | Catalog and playbook roots list every entry | `validate.sh --strict` on the child and the link checks |
| 003-hub-routing-aside-first | 004-alignment-findings-remediation | Every finding of the two reports is fixed or recorded with its evidence, and the packet gates are green | `validate.sh --strict` on the child, the four playbook packages, the routing gates and the 22-prompt replay |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
