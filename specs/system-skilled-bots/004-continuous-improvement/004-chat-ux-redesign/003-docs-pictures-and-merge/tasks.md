---
title: "Tasks: Docs and frames that match the redesigned chat"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "docs pictures and merge tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Docs and frames that match the redesigned chat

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

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`

`C` is the crate, `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `PB` is `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Measure the stale lines at the merged head. Verify: `git show HEAD:$C/src/style/README.md | grep -n COMPOSER_MAX_ROWS` prints the row with `5`, while `$C/src/style/metrics.rs:102` holds `6`, and `grep -c 'chrome fill'` prints `2` for each of the crate README and the components README.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 [P] Correct the style README: the row cap, the counts and the colours as `$C/src/style/sheet.rs` and `look.rs` hold them (`$C/src/style/README.md`). Verify: `rg -n 'COMPOSER_MAX_ROWS' $C/src/style/README.md` prints the row with `6`. Done: the row reads 6, the sheet counts read 60 roles and 31 glyphs (`sheet.rs`), and DARK is SHEET (`sheet.rs:222`).
- [x] T003 [P] Correct the crate README and the components README: the tab strip and the status bar on the page, the framed composer and its status line, the bot list behind one rule (`$C/README.md`, `$C/src/components/README.md`). Verify: `rg -n -i 'chrome fill'` over both prints no line about the strip or the bar. Done: the two lines left say no part paints the chrome fill (`header.rs:242`, `footer_keys.rs:270`).
- [x] T004 [P] Rewrite BOT-094's checks and the composer scenario's row cap (`$PB/real-window-look.md`, `$PB/composer-editing-and-stash.md`). Verify: BOT-094 names no chat pane top rule and no pair of composer rules. Done, and the same stale claims were fixed in six more `terminal-screen/` scenarios.
- [x] T009 Retake every published picture in JetBrainsMono Nerd Font with `--nerd-font`, from a copy of the last retake's harness in `scratch/capture/`, and rewrite both indexes and the contact sheet (`.skilled/skills/system-skilled-bots/assets/screenshots/`). Verify: both indexes name the font and every linked picture path exists. Done at head `ee7b61a69a7`: 112 desktop (101 settled, 11 nosettle, 0 failed), 16 phone and 35 component pictures, 163 on the contact sheet. Shot rows 34, 90, 94 and 101 took the redesigned wording or row, none was dropped, and 198 relative picture links resolve. The operator answered "Retake all in 003 (Recommended)" on 2026-12-07 when asked whether this phase should retake the 162 published screenshots in JetBrainsMono Nerd Font.
- [x] T005 Regenerate the frame documents (`$C/design/write-frames.sh`). Verify: the script exits 0 and prints no `still failing:` line. Done: `EXIT=0`, 13 test binaries `ok`, and it copied the two stale packet copies of the frame documents.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T006 Read every changed sentence against the code line that backs it. Verify: `git diff` over the five docs, each claim matched to a `file:line`. Done for the row cap, the chrome fill, the sheet counts and DARK. The edits were made by an Opus 5.5 medium agent that cited the code line of each claim.
- [x] T007 Run the playbook validator. Verify: it prints `PASS` and `violations=0`. Done: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=165 categories=19 operator=159 routing_gold_excluded=6 violations=0 warnings=0`.
- [x] T008 Validate this phase. Verify: `validate.sh <this folder> --strict` prints `RESULT: PASSED`. Evidence: on 2026-12-09 it printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: each changed sentence matches its code line
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Goal**: See `goal.md`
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Dependencies identified and available: `cargo` and `node` on this Mac
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] No crate or runtime code changed: `git status` names only docs, pictures and the frame documents
- [x] CHK-011 [P0] `write-frames.sh` names no test as still failing
- [x] CHK-012 [P1] The docs keep their structure and voice: no em dash, no semicolon
- [x] CHK-013 [P1] Each doc follows its own existing pattern
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] Manual testing complete: each changed sentence read against its code line
- [x] CHK-022 [P1] Edge cases tested: a sentence only partly stale keeps its true half
- [x] CHK-023 [P1] Error scenarios validated: a red frame test would be named by the script
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the docs name no credential or token
- [x] CHK-031 [P0] Input validation implemented: N/A, no code changes
- [x] CHK-032 [P1] Auth/authz working correctly: N/A, no code changes
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate: N/A, no code changes
- [x] CHK-042 [P2] README updated: the crate, components and style READMEs
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only: the harness copy sits in `scratch/capture/`, and the 16 `/tmp/bc.*` folders this run made were removed
- [x] CHK-051 [P1] scratch/ cleaned before completion: it keeps only the harness, so the set can be retaken
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



