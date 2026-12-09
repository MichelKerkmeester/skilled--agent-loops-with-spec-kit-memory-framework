---
title: "Feature Specification: Chat UX redesign closer to Claude Code and Warp, with JetBrains Mono Nerd Font by default"
description: "The bots chat, its input and its working line move closer to Claude Code and Warp in look and behaviour. `bots ui` runs in the terminal that started it, and opens its own window in JetBrains Mono Nerd Font when `--terminal <name>` asks for one."
trigger_phrases:
  - "chat ux redesign phase parent spec"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign"
    last_updated_at: "2026-12-07T10:56:57Z"
    last_updated_by: "coordinator"
    recent_action: "Phase parent created, child phases own continuity"
    next_safe_action: "Plan or resume a child phase folder"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-chat-ux-redesign"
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

# Feature Specification: Chat UX redesign closer to Claude Code and Warp, with JetBrains Mono Nerd Font by default

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | 004-chat-ux-redesign |
| **Predecessor** | 003-open-items-closeout |
| **Successor** | None |
| **Handoff Criteria** | The operator picks a mockup direction before any crate change; each phase validates strictly before the next |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots chat still reads like a log, not like the agent apps the operator uses every day. Every message carries its own meta line, the input is a thin ruled line with key hints in the global footer, and a run in progress shows only a small `is working… 0s` line. Typing lacks the `/` command menu, the `@` pickers, input history and paste folding those apps have. The screen also draws in whatever font the operator's terminal happens to use, so Nerd Font icons cannot be relied on and the published pictures are rendered in Menlo.

### Purpose
Make the bots chat look and behave like Claude Code and Warp, and open the terminal app in JetBrains Mono Nerd Font by default, as the operator ruled (Q182, Q184).

Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- References: Claude Code captured live in a tmux pane by the coordinator, Warp from its open-source clone as patterns only (Q185)
- Mockups of the input box, the transcript, the working indicator and the typing behaviour on real cell frames, for the operator to pick from
- The chosen look and logic built in the `bots-tui` crate and the runtime where the chat needs it
- JetBrains Mono Nerd Font by default: `bots ui` in its own terminal window with that font, Nerd Font icons on with today's marks as the fallback, a setup check that offers the install, and pictures re-rendered in that font (Q184)
  - Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
- Playbook scenarios and test conversations for every changed behaviour, run on external executors
- Docs, pictures and the merge into `main`

### Out of Scope
- A native desktop app: Q150 kept the screen a terminal UI
- Copying code or assets from Warp (AGPL-3.0) or Claude Code (closed source); both are studied as patterns only
- Installing the font without the operator's yes

### Files to Change
Summary across phases; each child's plan.md holds the detail.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/` | Modify | 002-chat-and-font-build | Chat, composer, working line, glyph sheet and the window launch |
| `.skilled/bin/bots.cjs`, `runtime/lib/` | Modify | 002-chat-and-font-build | `bots ui` window launch and the font check |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify/Create | 002, 003 | Scenarios for each changed behaviour |
| `.skilled/skills/system-skilled-bots/assets/screenshots/`, docs | Modify | 003-docs-pictures-and-merge | Pictures in the new font, docs matching code |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-references-and-mockups/ | Capture Claude Code and study Warp; mock up the chat, input, working line and typing in JetBrains Mono NF; the operator picks | Complete |
| 2 | 002-chat-and-font-build/ | Build the chosen look and logic, the font default, the own window and the setup check, tests red first, as three phases: the look, stop and progress, the window and font | Complete |
| 3 | 003-docs-pictures-and-merge/ | Scenario runs, docs, pictures in the new font, gate and the merge into `main` | Complete |
| 4 | 004-open-items-fixes/ | The open items phase 3 left: a stale comment and README, old scenario cells, gallery icons and the shot 108 emoji | In Progress |
| 5 | 005-tellurion-picks/ | Six terminal UI and UX picks from the Tellurion review, in three children | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-references-and-mockups | 002-chat-and-font-build | The operator has picked a direction | The ruling is recorded in this folder's `decision-record.md` |
| 002-chat-and-font-build | 003-docs-pictures-and-merge | The build passes its suites and review leaves no P0 or P1 | `npm test`, `cargo test`, the review report |
| 003-docs-pictures-and-merge | 004-open-items-fixes | Phase 003 pushed with its open items recorded | `cd94e5bc204` on `origin/main`, the items in its implementation summary |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None open. The terminal question was settled by Q186: the first installed of Ghostty, WezTerm, kitty and Terminal.app. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

- The phase parent tracks child phase folders for Chat UX redesign closer to Claude Code and Warp, with JetBrains Mono Nerd Font by default.
<!-- /ANCHOR:requirements -->
