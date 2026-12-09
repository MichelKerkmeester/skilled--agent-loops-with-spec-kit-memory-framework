---
title: "Feature Specification: Tellurion picks: six terminal UI and UX improvements for the bots screen"
description: "Six terminal UI and UX picks from the Tellurion review, built in the bots screen in three children: the working-run state, the command menu and failure draft, and focus-aware seen marks with a health page."
trigger_phrases:
  - "tellurion picks phase parent spec"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks"
    last_updated_at: "2026-12-08T06:40:00Z"
    last_updated_by: "claude-opus"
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

# Feature Specification: Tellurion picks: six terminal UI and UX improvements for the bots screen

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | scaffold/005-tellurion-picks |
| **Predecessor** | 004-open-items-fixes |
| **Successor** | None |
| **Handoff Criteria** | All three children close with their crate suites green, `write-frames.sh` clean, the review gate passed and strict validation passing |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Four reviews of Tellurion, a terminal that watches many coding agents, compared it with the bots terminal screen and found six small gaps that the operator meets daily. A working run's time column always reads `now`, so a run grinding for 43 minutes looks like one that just began. A dead run that still holds its bot reads as healthy work, because the screen drops the `leftover-child` reason the runtime sends. Waiting items are reached only by cycling `Alt+N`, and the command menu matches one run of letters, never initials. The screen marks runs seen and rings the bell whether or not anyone is at the terminal. The status read carries fix commands and holder names that no screen shows. And a failed run offers no quick way to ask its bot what went wrong. The ranking and its evidence are in `../../002-reference-repo-review/research/tellurion-review.md`.

### Purpose
An operator glancing at the screen can tell how long each run has worked, whether it is still alive, what waits on them and what to do about a failure, using only data the screen already reads.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Picks 1 and 2: the age of a working run, and a quiet or dead run named with its reason (child 001)
- Picks 3 and 6: waiting items and initials matching in the command menu, and a chat draft from a failed run (child 002)
- Picks 4 and 5: terminal focus deciding seen marks and notices, and a health page built from the status read (child 003)
- The launch default, added by the operator on 2026-12-08: plain `bots ui` draws in the terminal it was started in, whatever that terminal is, the way herdr does, and opens a window only when `--terminal` names one (child 004)

### Out of Scope
- Any change to a JSON payload contract, and any runtime change beyond the window choice of `bots ui` in child 004. Every other pick reads fields the screen already receives
- The other ranked picks of the review: routine live state, one query grammar, budget wording, the column summary, the terminal title, the outbox and the return summary
- Copying Tellurion code. It is AGPL-3.0, so only its patterns are taken

### Files to Change
Each child's `plan.md` holds its own file list. This table names the main surfaces only.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs`, `sidebar.rs`, `src/state/attention.rs` | Modify | 001-working-run-state | Working age and the quiet or dead reason |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/palette.rs`, `src/components/palette_panel.rs`, the chat keys | Modify | 002-menu-and-failure-draft | Waiting items, initials matching and the failure draft |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs`, `src/terminal.rs`, `src/model.rs`, a new health page component | Modify and Create | 003-focus-and-health-page | Focus events, seen and notice rules, the health page |
| `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` and its tests, the `bots ui` docs | Modify | 004-terminal-agnostic-launch | The in-place default and the named-terminal window |
| The crate's tests, design frames and the playbook leaves that quote changed cells | Modify | all | Tests for each behavior, regenerated frames and matching scenarios |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-working-run-state/ | The age of a working run, and a quiet or dead run named with its reason | Complete |
| 2 | 002-menu-and-failure-draft/ | Waiting items and initials in the command menu, and a chat draft from a failed run | Complete |
| 3 | 003-focus-and-health-page/ | Focus-aware seen marks and notices, and a health page from the status read | Complete |
| 4 | 004-terminal-agnostic-launch/ | `bots ui` runs in the terminal it was started in, like herdr; a window opens only when `--terminal` names one | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-working-run-state | 002-menu-and-failure-draft | 001's suites green and its review gate passed | `cargo test --release` ok and `validate.sh` on 001 prints `RESULT: PASSED` |
| 002-menu-and-failure-draft | 003-focus-and-health-page | 002's suites green and its review gate passed | `cargo test --release` ok and `validate.sh` on 002 prints `RESULT: PASSED` |
| 003-focus-and-health-page | 004-terminal-agnostic-launch | 003's suites green and its review gate passed | `cargo test --release` ok and `validate.sh` on 003 prints `RESULT: PASSED` |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None. The operator chose all six picks, this placement and three children on 2026-12-08, then added the launch default as a fourth child.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer
