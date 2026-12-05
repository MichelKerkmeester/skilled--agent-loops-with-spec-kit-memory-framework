---
title: "Implementation Plan: Phase 7: terminal-visual-recommendations"
description: "Builds the visual terminal items in the bots-tui crate in three committed steps, direction B with the polish pass, then the fold, the compact column and every defined bot, then reasons, fresh results, no motion and markdown blocks, each proved red then green and run twice through a playbook scenario."
trigger_phrases:
  - "terminal visual recommendations plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 7: terminal-visual-recommendations

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, the `bots-tui` crate under `runtime/bots-tui` |
| **Framework** | ratatui and crossterm, with the crate's own key table, reducer and style sheet |
| **Storage** | None. The fold and the seen runs live in memory for one screen session |
| **Testing** | `cargo test --locked` through `suite-lock.sh`, the golden, gallery and design-frame pins, and playbook scenarios BOT-120 to BOT-126 |

### Overview
The work lands in the order Q155 set: step 1 redraws the frame as direction B and applies the Q149 polish; step 2 adds the Activity fold, the compact bots column and every defined bot; step 3 adds reasons, the fresh-result weight, no motion and the markdown blocks child 006 handed over. Each step is one commit, its real frames are captured with the child's harness, and its scenarios run on both executors.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Each item in scope confirmed against the code and the fable source, with its red test recorded in `evidence/red-runs.md`
- [x] The baseline suite at child 006's close `a727f995f8c` recorded: 1123 passed, 0 failed, 1 ignored
- [x] The runtime halves named and handed to child 005

### Definition of Done
- [x] `cargo test --locked`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass
- [x] `validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`
- [ ] `evidence/scenario-runs.md` holds a stub row and an external row per new or changed scenario, every FAIL traced and rerun
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Elm-style reducer: a message updates the state, and the view reads it through a style sheet of roles and glyphs.

### Key Components
- **`layout/frame.rs` and `layout/pane.rs`**: the three bands, the body split by the column's width and the insets inside each rule.
- **`state/rows.rs`**: whether the Activity list folds and which group stands open.
- **`state/mod.rs` and `components/sidebar.rs`**: the column width at each size and the compact lines.
- **`update/reads.rs` and `state/attention.rs`**: the defined bots added after a status read, their rank and the walk that passes a bot a list cannot show.
- **`text/markdown.rs`**: the quote, task, table and rule blocks.

### Data Flow
A status read lands, `update` keeps the own identity's rows and adds a row for each defined bot with none. The view asks the state for the column width, splits the body, and draws the column from the attention order. The Activity screen measures the open list against the pane, folds the quiet groups when it is taller, and opens the group the selection is in.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Step 1 is direction B and the polish pass, step 2 the fold, the compact column and every defined bot, and step 3 the remaining fable items and the 006 handover. Each step ends with a commit, real frames and the scenario runs.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` runs through `suite-lock.sh` and must end with every target `ok`. The scenarios run through `pi-worker.sh` in a detached tmux under `env -i`, once with the stub executor and once with a `cli-pi` bot on llmgateway `glm-5.3-flash`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

No new crate. The status payload's `checkout.bots`, which the runtime already prints. The activity `reason` and `detail` fields are read when present and are the runtime's to add.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: an operator finds the new frame or a fold gets in the way. Revert the step's commit on the lane branch: `775d76dc1a2` for the fold and column, `6045d0e01d4` for step 3. No state outside the screen session changes.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Two fixes came from the scenario runs: the dock threshold and the bot walk.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `src/layout/pane.rs` | Decides the detail dock from the pane height | update: counts the text rows inside the rules | `the_dock_counts_the_text_rows_inside_the_rules` |
| `src/update/lists.rs` `show_bot_step` | Steps the shown bot for `Alt+J` and `Alt+K` | update: passes a bot the list holds no row for | `alt_j_on_a_list_passes_a_bot_with_no_row` |
| `src/state/attention.rs` `step_bot` | The next bot in attention order | update: built on `step_order` | the attention unit tests |
| `manual-testing-playbook/terminal-screen/*.md` | Describe the dock and the walk | update: BOT-066 and BOT-123 wording | validator `violations=0` |
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Step 1 ──► Step 2 ──► Step 3 ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Step 1 | Child 006's fix-round head | Step 2 |
| Step 2 | The step 1 frame and its committed screens | Step 3 |
| Step 3 | The step 2 commit and its scenario findings | Close |
| Close | The scenario runs, the docs and `validate.sh --strict` | The handoff |
<!-- /ANCHOR:phase-deps -->

---
