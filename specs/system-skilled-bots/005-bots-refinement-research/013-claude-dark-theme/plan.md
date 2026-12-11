---
title: "Implementation Plan: Claude Code dark theme for the bots terminal screen"
description: "Replace the dark and light colour values in the bots terminal sheet with Claude Code's dark palette and Claude's day palette, then update the pinned tests, docs and every terminal screenshot. The change edits colour values only, and the Rust suite, fmt and clippy gates plus a twelve-frame visual review prove it."
trigger_phrases:
  - "claude dark theme plan"
  - "claude code dark theme plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Claude Code dark theme for the bots terminal screen

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust, the `bots-tui` crate |
| **Framework** | None added |
| **Storage** | None |
| **Testing** | `cargo test --locked` (unit, pane, PTY and golden tests), `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` |

### Overview
This change replaces the colour values in the dark and light sheets of `runtime/bots-tui/src/style/sheet.rs` with Claude Code's dark palette and Claude's warm day palette. It keeps the terminal background unpainted, so the palette sets inks and fixed panel fills only. The colour pins, the golden tier file, five docs and all 132 terminal screenshots follow the new values. The proof is the Rust gates, the screenshot counts and a visual review of twelve frames.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `cargo test --locked --no-fail-fast` prints `1323 passed, 0 failed`, the same count as the baseline before the change
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: one style sheet with one entry per role, read by every screen.

### Key Components
- **`runtime/bots-tui/src/style/sheet.rs`**: holds the dark and light sheets. Without this change the dark accent stays `#afd7ff` and the needs-you ink stays `#d78787`.
- **`runtime/bots-tui/src/style/look.rs`**: its unit tests pin the colour values and enforce the contrast floors.
- **`assets/screenshots/terminal-screen/`**: the published pictures, the index and the contact sheet that show each screen.

### Data Flow
The screen picks a colour tier from the terminal's colour support. Each `tiers(...)` entry in the sheet holds a 16-colour name, a 256-colour index and a truecolor hex value, and the screen draws the value for the chosen tier. This change edits the truecolor hex values and their 256-colour indexes. The 16-colour names stay as they are.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this packet changes a theme and fixes no reported finding, so no fix surface applies.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup records the before values and the Claude Code source values. Implementation edits the sheet, its pinned tests and docs, then retakes the screenshots. Verification runs the Rust gates, counts the screenshots and reviews the twelve frames.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | Colour pins and contrast floors in `runtime/bots-tui/src/style/look.rs` | `cargo test --locked` |
| Integration | Pane tests in `tests/panes/` and `tests/panes.rs`, the PTY smoke test in `tests/pty_smoke.rs`, and the golden tier file in `tests/golden/tiers.txt` | `cargo test --locked --no-fail-fast` |
| Manual | Twelve frames: dark activity, inbox, approval overlay, command menu, chat with code, help panel, light chat, light theme list, no-colour, failure line, history search and health page | Image review of the PNG frames |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Claude Code 2.1.345 binary, source of the dark values | External | Green | The dark values cannot be re-checked against a newer binary |
| Rust toolchain (`cargo`, `rustfmt`, `clippy`) | External | Green | The suite, format check and lint cannot run |
| Packet 012 trial record (`../012-tui-style-trials/`) | Internal | Green | The Claude dark choice loses its evidence trail |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a colour pin, pane or golden test fails, or the twelve-frame review finds focus, needs-you, failed or quiet ink no longer distinct.
- **Procedure**: before the change is committed, restore the HEAD versions of the files listed in `spec.md` section 3. That brings back the `#afd7ff` accent. After it is committed, `git revert <commit>` undoes the change.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Packet close |
<!-- /ANCHOR:phase-deps -->

---
