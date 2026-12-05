---
title: "Implementation Summary"
description: "The terminal screen now reads as titled panes between a tab strip and a status bar of keys, keeps what needs you on one screen by folding the quiet Activity groups, keeps a bots column from 107 columns, lists every defined bot, marks fresh results, holds motion still on request and draws a reply's tables, quotes, checklists and rules as structure."
trigger_phrases:
  - "terminal visual recommendations implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations"
    last_updated_at: "2026-12-06T00:30:00Z"
    last_updated_by: "closeout-007-crate"
    recent_action: "Built steps 1 to 3 and filled the child docs"
    next_safe_action: "Coordinator runs the Opus medium review of the crate lane"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-terminal-visual-recommendations"
      parent_session_id: null
    completion_pct: 90
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 007-terminal-visual-recommendations |
| **Completed** | 2026-12-06 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The screen now has three bands: the tab strip, the body and a status bar that names only keys. Every pane stands in a thin rounded rule with its title on the top edge, so each count sits on the pane it counts. On a small terminal the quiet Activity groups fold to one line each, so what needs you and what failed stay on one screen.

### Phase 7: terminal-visual-recommendations

Step 1 drew direction B and the six polish changes, and retired the status row and the needs-you banner. Step 2 folded Scheduled, Done, Stopped and Recurring when the list is taller than its pane, opening a group while its heading or a row of it is selected. From 107 to 131 columns a compact bots column six cells wide shows each bot's tile and state glyph beside the list and its detail pane. The column lists every bot the checkout defines, and a bot that never ran stands last with `○` and `No run yet`. Step 3 drew a failed or stopped row's reason on a second line when the activity read carries one, made a fresh done run bold until its bot is shown, added `--no-motion` and `BOTS_NO_MOTION=1`, and drew a reply's quotes, task items, tables and rules as structure. Two defects the scenario runs found were fixed red first: a 30-row terminal docked the detail, and `Alt+J` stalled on a bot a list had no row for.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/bots-tui/src/components/{rule,pane_frame,status_line}.rs` | Modified | The titled rule, panes on the page and the status bar |
| `runtime/bots-tui/src/components/banner.rs` | Deleted | The needs-you banner the bar replaced |
| `runtime/bots-tui/src/components/{sidebar,activity_row,routine_row,group_heading,markdown}.rs` | Modified | The compact column, the idle mark, the reason line, the weight, the fold heading and the markdown spans |
| `runtime/bots-tui/src/state/{mod,rows,attention}.rs` | Modified | The column width, the fold, the rank of a never-run bot and the walk |
| `runtime/bots-tui/src/layout/{frame,pane}.rs`, `src/style/{look,sheet,metrics}.rs` | Modified | The bands, the split by column width, the insets, the new role, glyphs and widths |
| `runtime/bots-tui/src/update/{mod,lists,reads}.rs`, `src/{app,lib,main,model}.rs` | Modified | Clicks, the walk, the defined bots, no motion and the optional fields |
| `runtime/bots-tui/src/text/markdown.rs` | Modified | Quotes, task items, tables and rules |
| `runtime/bots-tui/tests/`, `design/`, `tests/golden/` | Created and modified | `tests/panes/fold.rs`, `tests/panes/column.rs`, pins, goldens, design frames and new gallery states |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `feature-catalog/terminal-screen/terminal-screen.md`, crate READMEs | Modified | The changed behaviour |
| `manual-testing-playbook/` | Created and modified | BOT-120 to BOT-126, the index, and BOT-066, BOT-076, BOT-121 and BOT-123 wording the runs corrected |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Three steps, each one commit with its real frames under `evidence/screens/<step>/`: step 1 at `75b3b13a07b`, `b16676a1ced` and `462051ae830`, step 2 at `775d76dc1a2`, step 3 at `6045d0e01d4`. Each behaviour was pinned by a failing test first (`evidence/red-runs.md`, 22 red outputs). The goldens and design frames were rewritten and read back. Each new or changed scenario ran on the release binary through an external DeepSeek pi worker, once on the stub and once on a `cli-pi` bot on llmgateway `glm-5.3-flash` (`evidence/scenario-runs.md`). The whole suite ran through `suite-lock.sh`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The list folds only when it is taller than its pane | The fable item reads "when the rows outgrow the body", and a list that fits loses nothing by drawing open |
| A folded heading takes the selection like a row | One key opens a group and leaving it folds it again, so no new key is needed |
| The compact column is six cells, its rule included, with no title | At 107 columns the main region keeps 98, the width the detail pane needs |
| A defined bot with no status row is added after the own-identity filter | The status read's `checkout.bots` already names every defined bot, so no runtime change was needed |
| The reason fields are optional and read ahead of the runtime | A row from today's runtime keeps its one line, and the runtime half goes to child 005 |
| A fresh result takes a weight, not a colour | The sheet's tests hold that Mono keeps every weight |
| A table wider than the reply keeps its rows as typed | Cutting a cell hides text the reader cannot scroll to |
| On a list the walk passes a bot with no row | Without it `Alt+J` stalled on a never-run bot and never wrapped |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --locked` through `suite-lock.sh` | PASS, 1122 passed, 0 failed, 1 ignored at `6045d0e01d4`. Baseline at `a727f995f8c`: 1123. The diff adds 27 tests and removes 28 with the retired frame, banner and status row |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | PASS, both exit 0 with no warning |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS, `scenarios=105`, `violations=0 warnings=0` |
| Scenario runs | `evidence/scenario-runs.md`, one stub and one external row per scenario |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No reason draws yet.** The runtime's activity and routines reads do not emit `reason` or `detail`, so a failed row keeps its one line until child 005 adds them.
2. **`bots ui` does not forward `--no-motion`.** `BOTS_NO_MOTION=1` passes through; the flag needs the runtime CLI's allowlist.
3. **One letter per bot in the compact column.** Bots that share a first letter draw the same tile; the glyph and the order still differ.
4. **No theme follow.** 3.6's re-read of the background after a light or dark switch was not built; the DA1 end marker it pairs with was already in place.
5. **A long reply shows from its start.** At 80x24 a reply taller than the pane needs a scroll to reach its last line, with no marker below; this is how a long reply drew before this child.
<!-- /ANCHOR:limitations -->

---
