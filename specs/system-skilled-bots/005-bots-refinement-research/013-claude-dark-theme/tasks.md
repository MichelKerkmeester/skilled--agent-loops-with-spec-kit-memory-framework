---
title: "Tasks: Claude Code dark theme for the bots terminal screen"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "claude dark theme tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Claude Code dark theme for the bots terminal screen

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

`C` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`, the crate root. `S` is `$C/src/style/sheet.rs`. Run every verify command from the worktree root with both set.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record the before values from the committed sheet (`$S` at HEAD). Verify: `git show HEAD:$S | grep -n -E 'accent:|needs_you:'` prints six lines, and lines 18, 23, 235 and 237 carry `#afd7ff`, `#d78787`, `#1d6fb8` and `#af5f5f`.
- [x] T002 [P] Confirm the nine Claude Code dark values in the installed binary (`~/.local/share/claude/versions/2.1.345`). Verify: `grep -a -c -F 'rgb(215,119,87)'` on the binary prints 1, the same for `rgb(177,185,249)`, `rgb(153,153,153)`, `rgb(255,107,128)`, `rgb(255,193,7)`, `rgb(78,186,101)`, `rgb(253,93,177)` and `rgb(80,80,80)`, and `grep -a -c -F 'rgb(55, 55, 55)'` prints 1 with spaces after the commas.
- [x] T003 [P] Confirm the crate holds the change and nothing is committed (`$C`). Verify: `git --no-optional-locks status --short -- $C` prints 13 modified paths and no untracked path.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Set the dark sheet's accent, working, needs-you, error, stale, code, keyword and quiet inks, and its fixed fills, to Claude Code's dark values (`$S`). Verify: `grep -n 'accent:' $S` prints line 21 with `hex("#b1b9f9")`.
- [x] T005 Set the light sheet's inks and panel fills to Claude's warm day values (`$S`). Verify: `grep -n 'accent:' $S` prints line 239 with `hex("#121212")`.
- [x] T006 Update the colour pins and contrast floors in the unit tests (`$C/src/style/look.rs`). Verify: `git --no-optional-locks diff --stat -- $C/src/style/look.rs` lists the file as changed.
- [x] T007 Update the pane and PTY tests to the new colours (`$C/tests/panes/`, `$C/tests/panes.rs`, `$C/tests/pty_smoke.rs`). Verify: `git --no-optional-locks status --short -- $C/tests/panes $C/tests/panes.rs $C/tests/pty_smoke.rs` lists eight modified paths.
- [x] T008 Re-record the colour values in the golden tier file (`$C/tests/golden/tiers.txt`). Verify: with the `fg=` and `bg=` values masked, `diff` of the HEAD file and the worktree file exits 0.
- [x] T009 Update the five docs that named the old colours (`$C/README.md`, `$C/src/style/README.md`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/themes-and-theme-list.md`). Verify: `grep -rn -E '#afd7ff|#d78787|#1d6fb8'` over those five files prints nothing.
- [x] T010 Retake the 132 terminal-screen PNGs, 116 desktop and 16 mobile (`.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/`). Verify: `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/*.png | wc -l` prints 116, and the mobile folder prints 16 the same way.
- [x] T011 Rebuild `contact-sheet.html` with 168 images and set the `index.md` header to version 1.4.0.0 (`.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/`). Verify: `grep -o '<img' contact-sheet.html | wc -l` prints 168, and `grep -n '1.4.0.0' index.md` prints line 10.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Run the full suite in the crate (`$C`). Verify: `cargo test --locked --no-fail-fast` prints `1323 passed, 0 failed`.
- [x] T013 Run the format check and the lint gate in the crate (`$C`). Verify: `cargo fmt --check` exits 0, and `cargo clippy --locked --all-targets -- -D warnings` exits 0.
- [x] T014 Review the twelve captured frames visually and record the verdict in `implementation-summary.md`. Verify: `grep -n 'twelve' implementation-summary.md` prints one line.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
- [x] `implementation-summary.md` records the suite result and the twelve-frame verdict
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

This packet has no blocked tasks. A `[B]` task would name its blocker, and the packet could not close until that blocker cleared.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Verify: `grep -c '^| REQ-' spec.md` prints 7.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Verify: `grep -n '^## 4' plan.md` prints one line.
- [x] CHK-003 [P1] Dependencies identified and available. Verify: `command -v cargo` prints a path, and the Claude Code binary exists at `~/.local/share/claude/versions/2.1.345`.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Format check passes. Verify: `cargo fmt --check` exits 0.
- [x] CHK-011 [P0] Lint check passes with no warnings. Verify: `cargo clippy --locked --all-targets -- -D warnings` exits 0.
- [x] CHK-012 [P1] Error handling implemented: N/A, the change edits colour values, tests and docs, and adds no error path.
- [x] CHK-013 [P1] Code follows project patterns. Verify: `grep -n 'accent:' $S` shows the same `tiers(name, idx(n), hex("..."))` form on both sheets.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Verify: every row of `acceptance-criteria.md` reads Met.
- [x] CHK-021 [P0] Manual testing complete. Verify: the twelve frames are reviewed (T014).
- [x] CHK-022 [P1] Edge cases tested. Verify: the 256-colour capture tier and the no-colour frame are in the review set.
- [x] CHK-023 [P1] Error scenarios validated. Verify: the failure-line frame is in the review set, and the error ink `#ff6b80` holds 3.0:1 on each fixed fill under the pins in `look.rs`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A: this packet fixes no reported finding, so no finding class applies.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Verify: `git --no-optional-locks status --short -- $C` lists no untracked path, and the change adds colour values only.
- [x] CHK-031 [P0] Input validation implemented: N/A, the change reads no input.
- [x] CHK-032 [P1] Auth/authz working correctly: N/A, the change touches no access path.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, tasks and summary name the same dark accent. Verify: `grep -l 'b1b9f9' spec.md tasks.md implementation-summary.md` lists all three files.
- [x] CHK-041 [P1] Code comments adequate. Verify: `grep -n -E '[Pp]acket|[Pp]hase|task|0[0-9]{2}-' $S` prints nothing.
- [x] CHK-042 [P2] README updated. Verify: `grep -rn -E '#afd7ff|#d78787|#1d6fb8' $C/README.md $C/src/style/README.md` prints nothing.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Verify: `find specs/system-skilled-bots/005-bots-refinement-research/013-claude-dark-theme/scratch -type f` prints only `.gitkeep`.
- [x] CHK-051 [P1] scratch/ cleaned before completion. Verify: the same `find` command prints only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-11
<!-- /ANCHOR:summary -->

---
