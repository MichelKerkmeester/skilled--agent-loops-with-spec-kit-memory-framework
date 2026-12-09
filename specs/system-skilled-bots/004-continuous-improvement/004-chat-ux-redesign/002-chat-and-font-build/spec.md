---
title: "Feature Specification: Chat and font build"
description: "Builds direction C in Claude Code's colours, a stop and a progress text for a chat send, and the bots screen's own window in JetBrainsMono Nerd Font, as three phases on separate parts of the code. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`."
trigger_phrases:
  - "chat and font build"
  - "chat and font build phase parent"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->

# Feature Specification: Chat and font build

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | 004-chat-ux-redesign |
| **Predecessor** | 001-references-and-mockups |
| **Successor** | 003-docs-pictures-and-merge |
| **Handoff Criteria** | All three phases close with their suites green and a review that leaves no P0 or P1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator picked direction C and Claude Code's colours (Q186, Q187) and ruled on its scope (Q188), but the bots screen still draws today's boxed chat in the sheet's own inks. A chat send cannot be stopped, its working line carries only seconds, and `bots ui` runs in whatever terminal and font started it.

### Purpose
Build what Q184 and Q186 to Q188 decided, test first, in three phases that each touch their own part of the code.

> **Phase-parent note:** This spec.md is the only authored planning document at this level. Plans, tasks, criteria and continuity live in the three phase children below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The look of direction C in Claude Code's colours across all four tabs, the bot list behind one thin rule, the framed input, the status line with the branch, and Nerd Font icons with today's marks as the fallback
- Esc stops a pending chat send, and the working line shows a short progress text the bots CLI reports
- `bots ui` opens its own window in Ghostty, WezTerm, kitty or Terminal.app in JetBrainsMono Nerd Font, and the setup check names the font and offers its install
  - Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`.

### Out of Scope
- Docs, published pictures and the merge: phase 003 of the parent packet owns them
- The `/` command menu, `@` pickers, input history and paste folding: Q186 to Q188 did not put them in this build
- Installing the font on any machine without the operator's yes (parent D6)

### Files to Change
Summary across phases. Each child's plan.md holds the detail.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/`, `components/`, `screens/`, `layout/` | Modify | 001-claude-code-look | Palette, chat layout, input frame, status line, bot list rule, icon tier |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/`, `keys/`, `update/` | Modify | 002-stop-and-progress | Esc stop and the progress text in the working line |
| `.skilled/bin/bots.cjs` | Modify | 002, 003 | The progress lines of a chat send, the window launch and the font check |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Create | 001, 002, 003 | One scenario per changed behaviour |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, verification, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-claude-code-look/ | Direction C in Claude Code's colours: palette, transcript marks, framed input, status line with the branch, bot list rule, icon tier | Complete |
| 2 | 002-stop-and-progress/ | Esc stops a pending chat send, and the working line shows the progress text the bots CLI reports | Complete |
| 3 | 003-own-window-and-font/ | `bots ui` in its own window in JetBrainsMono Nerd Font in one of four terminals, and the font row in the setup check. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-claude-code-look | 002-stop-and-progress | The look is in the crate with goldens rewritten and its suites green | `cargo test --locked` exits 0, the phase validates strictly |
| 002-stop-and-progress | 003-own-window-and-font | Esc stops a send and the working line shows the CLI's progress text, with both suites green | `npm test` and `cargo test --locked` exit 0, the phase validates strictly |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None at this level. Each child names its own.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Rulings**: `../decision-record.md` Q184 and Q186 to Q188
- **Mockups**: `../001-references-and-mockups/scratch/mockups/`

---

<!-- ANCHOR:requirements -->
## 5. REQUIREMENTS

- The phase parent tracks the three build phases of the chat redesign and the font default. Each child owns its requirements.
<!-- /ANCHOR:requirements -->
