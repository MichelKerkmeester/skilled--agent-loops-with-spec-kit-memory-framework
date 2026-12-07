---
title: "Tasks: The bots screen in its own window in JetBrainsMono Nerd Font"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "own window and font tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: The bots screen in its own window in JetBrainsMono Nerd Font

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
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [ ] T001 Record the baseline test count of the runtime suite (`scratch/baseline.txt`). Verify: `npm test` exits 0 and its count is in the file.
- [ ] T002 Read Ghostty's, WezTerm's, kitty's and Terminal.app's docs for opening a window that runs a command in a named font, and cite each (`scratch/terminal-flags.md`). Verify: the file has one row per terminal with its doc link and the argv.
- [ ] T003 Try the Ghostty argv and the Terminal.app route for real on this Mac (`scratch/terminal-flags.md`). Verify: both windows show JetBrainsMono NF, recorded with the command that opened each.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [ ] T004 Write failing tests for the pick and each argv, then add the module (`runtime/lib/ui-window.ts`). Verify: the pick follows Ghostty, WezTerm, kitty, Terminal.app and each argv matches `scratch/terminal-flags.md`.
- [ ] T005 Write failing tests for each in-place case, then add the rules (`runtime/lib/ui-window.ts`). Verify: off macOS, SSH, tmux or screen, no TTY, `--terminal here` and the window marker each run in place.
- [ ] T006 Write failing tests for `--terminal`, then wire the module and the flag into the verb and its usage text (`.skilled/bin/bots.cjs`). Verify: a missing terminal exits 2 with the ones found, and the window is spawned detached with no shell.
- [ ] T007 Write failing tests for the font row on a fake folder, then add the row and its gated install step (`runtime/lib/setup-steps.ts`). Verify: the row passes with the font file, warns without it with the brew command, and the install runs only after a yes.
- [ ] T008 Add the font row to the doctor's report and sync the runtime mirrors (`.skilled/commands/doctor/bots.md`). Verify: `rg -n "font" .skilled/commands/doctor/bots.md` prints the row and the mirror check passes.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T009 Run the suite and the typecheck (`runtime/`). Verify: both exit 0 and the count is above the T001 count.
- [ ] T010 Open `bots ui` from Terminal.app on this Mac and ask the operator to look (`scratch/captures/`). Verify: a Ghostty window shows the screen in JetBrainsMono NF with the icons, and the operator confirms.
- [ ] T011 Write the window and font scenarios and run them on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and both verdicts are recorded in `goal.md`.
- [ ] T012 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed: the live run on this Mac and the executor scenarios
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
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] Requirements documented in spec.md
- [ ] CHK-002 [P0] Technical approach defined in plan.md
- [ ] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] Code passes lint/format checks
- [ ] CHK-011 [P0] No console errors or warnings
- [ ] CHK-012 [P1] Error handling implemented
- [ ] CHK-013 [P1] Code follows project patterns
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met
- [ ] CHK-021 [P0] Manual testing complete
- [ ] CHK-022 [P1] Edge cases tested
- [ ] CHK-023 [P1] Error scenarios validated
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`.
- [ ] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep.
- [ ] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests.
- [ ] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases.
- [ ] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed.
- [ ] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state.
- [ ] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] Every launch is an argv with no shell: `rg -n "shell: true|exec\(" runtime/lib/ui-window.ts .skilled/bin/bots.cjs` finds none in the launch path.
- [ ] CHK-031 [P0] Nothing is installed without a yes: the install step test with no TTY runs no command.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec/plan/tasks synchronized
- [ ] CHK-041 [P1] Code comments adequate
- [ ] CHK-042 [P2] README updated (if applicable)
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Temp files in scratch/ only
- [ ] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 0/12 |
| P1 Items | 12 | 0/12 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



