---
title: "Implementation Plan: Claude Code look for the bots screen"
description: "Changes the sheet to Claude Code's colour roles, then redraws the chat as direction C, the bot list behind one rule and an icon tier behind a flag, each step test first, with goldens rewritten one kind of change at a time."
trigger_phrases:
  - "claude code look plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Claude Code look for the bots screen

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust 2021, the `bots-tui` crate |
| **Framework** | ratatui on crossterm |
| **Storage** | None |
| **Testing** | `cargo test --locked`: unit tests, `tests/golden`, `tests/gallery`, `tests/chat` |

### Overview
The colour change lives in `style/sheet.rs`, because every component names a role and never a value. The layout change lives in the chat's components and its layout module, which measure rows for the transcript, the input frame and the status line. Each step lands as a failing test first, then the change, then the goldens it moved.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented: `spec.md` sections 2 and 3
- [x] Success criteria measurable: `spec.md` section 5
- [x] Dependencies identified: the C frames in `../../001-references-and-mockups/scratch/mockups/frames/` exist

### Definition of Done
- [ ] All acceptance criteria met
- [ ] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0, and `cargo clippy --locked --all-targets -- -D warnings` exits 0
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
One sheet, many roles. A component names a role, the sheet decides its value.

### Key Components
- **`style/sheet.rs`**: the inks behind every role. The Claude Code roles go in here and reach every tab with no component change.
- **`style/look.rs` `Glyph`**: gains an optional Nerd Font icon beside the glyph and its ASCII stand-in, and `Look::glyph` picks the icon only when the look was built with the font on.
- **`components/chat_status.rs`**: the one new file. Today's `status_line.rs` is the right end of the global footer and has another job, so the line under the input frame gets its own component rather than a second mode in that one.
- **`state/context.rs`**: holds the branch, read with `git rev-parse --abbrev-ref HEAD` in the checkout on each read cycle.

### Data Flow
The read cycle fills the branch into the screen's context. The chat screen measures the status line and the input frame from the bottom up, gives the transcript the rows that are left, and draws each part with the roles of the one look.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `style/sheet.rs` inks | Values for every role | update | The sheet's value test asserts each new value |
| Golden and gallery frames | Record each component's drawn cells | update | `BOTS_GOLDEN_WRITE=1 cargo test --test golden`, then the diff is read before commit |
| `design/write-frames.sh` and the design mockups | Draw the published frames | not a consumer in this phase | The parent's phase 003 regenerates them |
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the test count and the goldens at `164d7c60536`. Implementation lands the palette, then the transcript and input, then the status line and bot list, then the icon tier, each with its failing test first. Verification reruns the whole crate suite, captures the binary at 132x30 and 80x24 beside the C frames and runs the playbook scenario on an external executor. `tasks.md` holds the ordered work.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | The sheet's values, the glyph picker, the branch read's fallback, the status line at widths 80 and 132 | `cargo test --locked` |
| Integration | The chat screen's goldens at 132x30 and 80x24, and the gallery's 16-colour and ASCII frames | `tests/golden`, `tests/gallery` |
| Manual | The release binary on the stub, captured with the 008 harness and set beside the C frames, and one playbook scenario on an external executor | tmux, `render.py`, the executor CLI |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `git` on the path | External | Green | The status line drops the branch |
| JetBrainsMono Nerd Font in `~/Library/Fonts` | External | Green | Only the icon check and the pictures need it |
| An external executor CLI for the playbook | External | Green | The scenario waits, the crate work does not |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the screen loses a layout at 80x24, in 16 colours or with `--ascii`, or the operator rejects the look in the captures.
- **Procedure**: revert this phase's commits on the worktree branch with `git revert`. Nothing is pushed until the parent's phase 003.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | The C frames and Q186 to Q188 | Implementation |
| Implementation | The baseline test count | Verification |
| Verification | Every implementation task | Phase 002 of this parent |
<!-- /ANCHOR:phase-deps -->

---
