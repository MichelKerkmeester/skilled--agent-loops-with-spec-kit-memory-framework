---
title: "Implementation Plan: Phase 1: deferred-review-findings"
description: "Fixes the deferred findings of the terminal UX build in the bots-tui crate, the sk-doc packager and the redirect census, narrows the crate's folder visibility under Q143 and ticks the open rows of 020.006 and 020.007, each behaviour fix red first and each one run as a playbook scenario."
trigger_phrases:
  - "deferred review findings plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: deferred-review-findings

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021 (bots-tui), Python 3 (packager), JSON |
| **Framework** | ratatui 0.30 with the crossterm backend |
| **Storage** | None |
| **Testing** | `cargo test`, pytest, `node --test`, the playbook validator |

### Overview
The crate gains a thin backend wrapper that joins each run of same-target link cells into one OSC 8 pair, and the chat send's reply names its conversation so a failed line goes back only where it was written. The packager walks into crates and skips only what cargo owns, the redirect names the moved folder, and the visibility of folder items narrows where the compiler allows. Each fix is proven by a test that failed first and, for the two crate behaviours, by a playbook scenario run twice.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `suite-lock.sh <WT> cargo test --locked --manifest-path <crate>/Cargo.toml` exits 0, and fmt and clippy with `-D warnings` exit 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Backend decorator and message field.

### Key Components
- **`pane_frame::LinkRuns`**: wraps the crossterm backend and rewrites each draw's link cells into runs, because the buffer must keep a whole pair per cell for the diff to stay correct.
- **`Msg::ChatSent.conversation`**: names the conversation the send was written in, because the restore had only the bot to compare.

### Data Flow
`link_cells` writes a whole pair into each link cell, ratatui's diff picks the changed cells, `LinkRuns::draw` joins neighbouring same-target cells of that draw into one open, the characters and one close, and the crossterm backend writes them. The chat worker copies the job's conversation onto `Msg::ChatSent`, and `on_chat_sent` passes it to `restore_failed_text`, which compares bot and conversation.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup measures the baseline and confirms each finding, Implementation runs red, fix, green per item, and Verification runs the whole gate, the scenarios and the strict validations.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each behaviour fix has one test that failed before the fix: `dl_11_a_long_link_costs_one_pair_per_row`, `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from` and `test_kebab_case_check_still_names_authored_files_inside_a_crate`. The split-link test `dl_11_a_redrawn_link_closes_every_open` runs through the wrapper too. The narrowing is checked by the compiler, one item at a time for the items a name search could not settle.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`cargo`, `python3` with pytest, `node`, `tmux` and `script` for the scenario runs, and the `pi` CLI on llmgateway for the external runs. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: a terminal shows a link left open or a garbled frame after the merge. Revert the child's commit. Every change is in that one commit, and none touches stored state.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `pane_frame::link_cells` | Writes the per-cell pair the diff needs | unchanged | `dl_11_a_redrawn_link_closes_every_open` |
| `pane_frame::LinkRuns` and `lib.rs` | The backend the screen draws through | update | `dl_11_a_long_link_costs_one_pair_per_row`, BOT-090 |
| `update::chat::restore_failed_text` and `restore_queued_text` | Put a line back into the draft | update | `tx_06_` tests, BOT-089 |
| `data::run_chat` | Produces `Msg::ChatSent` | update | `data::tests::chat_job_replies_with_its_outcome` |
| `package_skill.py validate_generated_paths` | Kebab-case walk | update | pytest and the bots skill `--check` |
| `cite-drift-redirects.json` | Redirect census read by the drift scan and gate | update | gate and its tests |

Same-class producers: `rg -n 'Msg::ChatSent \{' src tests` lists every constructor, each updated. `rg -n 'CrosstermBackend::new' src` names the one production terminal, now wrapped.
<!-- /ANCHOR:affected-surfaces -->

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The fast-forward to `system-skilled-bots` | Implementation |
| Implementation | The baseline and each red run | Verification |
| Verification | Every fix green | The close and the handoff |
<!-- /ANCHOR:phase-deps -->

---
