---
title: "Implementation Plan: Phase 6: terminal-ux-recommendations"
description: "Builds the screen halves of the terminal UX items in the bots-tui crate: a new attention module the sidebar, tab bar, keys and notices read, new key rows and handlers, and a markdown link branch, each proved red then green by a crate test and by a playbook scenario run twice."
trigger_phrases:
  - "terminal ux recommendations plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 6: terminal-ux-recommendations

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, the `bots-tui` crate under `runtime/bots-tui` |
| **Framework** | ratatui and crossterm, with the crate's own key table and reducer |
| **Storage** | None. The seen runs live in memory for one screen session |
| **Testing** | `cargo test --locked`, the golden and design-frame pins, and playbook scenarios BOT-100 to BOT-105 |

### Overview
One new module, `src/state/attention.rs`, answers which items wait, which bot needs the operator most and which runs are unseen. The sidebar, the tab bar, the key handlers and the notice code read it instead of keeping their own copies. Each item was confirmed against the code, pinned by a failing test, built, and then run twice through a playbook scenario.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Each fable-review item in scope confirmed against the code, with its red test recorded in `evidence/red-runs.md`
- [x] The baseline suite at the merged head recorded: 1101 passed, 0 failed, 1 ignored
- [x] The runtime halves named and handed to child 005

### Definition of Done
- [ ] `cargo test --locked`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass
- [ ] `validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`
- [ ] `evidence/scenario-runs.md` holds a PASS row per scenario and executor
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Elm-style reducer: a message updates the state, and the view reads it.

### Key Components
- **`state/attention.rs`**: the one place that ranks bots, walks waiting items and tracks seen runs. Without it the sidebar, tab bar and handlers would each keep their own rule.
- **`update/lists.rs` and `update/overlay.rs`**: the `Alt+N` walk, the bot step and the move-on after a landed answer.
- **`app.rs` and `notify_osc.rs`**: notices by item id and by failed run, and the Kitty sequence.

### Data Flow
A status or inbox read lands, `update` reduces it, then counts the shown bot's run as seen. The view draws the column from `bots_by_attention` and the Activity count from `unseen_count`. After each read the app compares the waiting ids and failed runs with the ones it already noticed and posts one notice for the new ones.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup confirms each item and records the red runs, Implementation builds one item per task, and Verification runs the suite, the validator and the twelve scenario runs.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` runs through `suite-lock.sh` and must end with every target `ok`. The scenarios run through `pi-worker.sh` in a detached tmux under `env -i`, once with the stub executor and once with a `cli-pi` bot.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

No new crate. The status payload's `lastRun.runId` field, which the runtime already prints.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: an operator finds a key or the move-on after an answer gets in the way. Revert the one commit on the lane branch. No state outside the screen session changes.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The fast-forward to `5b3abed93dd` | Implementation |
| Implementation | The red runs in `evidence/red-runs.md` | Verification |
| Verification | The release binary and the suite lock | The commit and handoff |
<!-- /ANCHOR:phase-deps -->

---
