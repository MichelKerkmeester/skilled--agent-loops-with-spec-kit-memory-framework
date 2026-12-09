---
title: "Tasks: Phase 4: terminal-agnostic-launch"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "terminal agnostic launch tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: terminal-agnostic-launch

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

`K` is `.skilled/skills/system-skilled-bots`. `R` is `K/runtime`, where every `npx` and `npm` command runs.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Confirm the one caller of the pick and how `--nerd-font` flows in place (`.skilled/bin/bots.cjs`). Verify: `rg -n "planWindow|nerd-font'\] === true" .skilled/bin/bots.cjs` prints the `planWindow` call and the in-place `args.push('--nerd-font')` line.
- [x] T002 List the docs that say `bots ui` opens a window by default (`K`). Verify: `rg -n -i "first installed|own window" K --glob '*.md'` lists BOT-188, its root summary and BOT-189's overview.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Return in place with the reason `the current terminal` when `--terminal` has no value, and rewrite the module header and the `planWindow` doc comment (`K/runtime/lib/ui-window.ts`). Verify: `npm run typecheck` exits 0.
- [x] T004 Rewrite the `bots ui` usage and help lines to say the default runs in the current terminal and `--terminal <name>` opens a window (`.skilled/bin/bots.cjs`). Verify: `node .skilled/bin/bots.cjs --help | rg -n "current terminal"` prints a `ui` line.
- [x] T005 Cover the default, `here`, each named terminal, not-installed, and tmux, SSH and no TTY with a named terminal (`K/runtime/tests/ui-window.vitest.ts`). Verify: `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes.
- [x] T006 Prove `--nerd-font` reaches the screen with no `--terminal` (`K/runtime/tests/cli-ui.vitest.ts`). Verify: `npx vitest run --no-coverage tests/cli-ui.vitest.ts` passes.
- [x] T007 Restate BOT-188 for the new default and add a default turn at a pseudo-terminal (`K/manual-testing-playbook/terminal-screen/ui-own-window.md`). Verify: `rg -n "default: exit=7" K/manual-testing-playbook/terminal-screen/ui-own-window.md` prints the turn and its expected line, and the block run with its stand-in prints `default: exit=7` and the count `1`.
- [x] T008 Update the BOT-188 summary, its category line and its index row (`K/manual-testing-playbook/manual-testing-playbook.md`). Verify: `rg -n "BOT-188 \|" K/manual-testing-playbook/manual-testing-playbook.md` prints the new title twice.
- [x] T009 Restate why the setup check has a font row (`K/manual-testing-playbook/terminal-screen/setup-font-row.md`). Verify: `rg -n "own window" K/manual-testing-playbook/terminal-screen/setup-font-row.md` prints nothing.
- [x] T010 Say where the screen draws and what `--terminal` and `--nerd-font` do (`K/USER-GUIDE.md`). Verify: `rg -n -- "--terminal ghostty" K/USER-GUIDE.md` prints one line.
- [x] T011 Say in the run section where the verb draws the screen (`K/runtime/bots-tui/README.md`). Verify: `rg -n "draws the screen in the terminal it was run in" K/runtime/bots-tui/README.md` prints one line.

Added on the operator's "leave nothing open" (2026-12-08), after the review gate:

- [x] T017 Rename the default `--nerd-font` case so it claims only that the flag reaches the in-place screen (`K/runtime/tests/cli-ui.vitest.ts`). Verify: `rg -n "passes --nerd-font through to the in-place screen with no --terminal" K/runtime/tests/cli-ui.vitest.ts` prints line 551. [EVIDENCE: K/runtime/tests/cli-ui.vitest.ts:551 - renamed, passes in the 63-test run]
- [x] T018 Return in place with the reason `unknown terminal` for a name that is not one of the terminals, and cover it (`K/runtime/lib/ui-window.ts`, `K/runtime/tests/ui-window.vitest.ts`). Verify: `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes the unknown-name case and fails it with the old line restored. [EVIDENCE: K/runtime/lib/ui-window.ts:203 and K/runtime/tests/ui-window.vitest.ts:52 - negative control printed `Tests  1 failed | 22 passed (23)`, the fixed line `Tests  59 passed (59)` with cli-ui]
- [x] T019 Let the step-line case's host session dispatch the claude stub, because the CLI's recursion guard reads the real process tree (`K/runtime/tests/cli-chat.vitest.ts`). Verify: `npx vitest run --no-coverage tests/cli-chat.vitest.ts` prints `Tests  23 passed (23)` from a Claude Code session. [EVIDENCE: K/runtime/tests/cli-chat.vitest.ts:612-617 - 23 passed; before the fix the send exited 1 with `recursion-guard-ancestry`]
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Run the typecheck (`K/runtime`). Verify: `npm run typecheck` exits 0.
- [x] T013 Run the three named test files (`K/runtime/tests`). Verify: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` prints no failed test.
- [x] T014 Run the full suite (`K/runtime`). Verify: `npm test` prints a summary line with no failed test. [EVIDENCE: two runs on 2026-12-08 each printed `Test Files  102 passed (102)` and `Tests  1935 passed (1935)`, exit 0]
- [x] T015 Validate the playbook package (`K/manual-testing-playbook`). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0`.
- [x] T016 Check no doc still claims a default window (`K`). Verify: `rg -n -i "first installed" K --glob '*.md'` prints nothing.

T014 was open at the review gate: `npm test` printed `Tests  2 failed | 1932 passed (1934)`. The step-line case in `tests/cli-chat.vitest.ts` failed because its `cli-claude-code` bot ran through the CLI, whose recursion guard read a `claude` ancestor from the Claude Code session that started the suite and refused the dispatch; run outside that process tree it passed unchanged. T019 fixes it. The runner timing case read 2727 ms once under load; it passed in three later full runs, and its own pre-dispatch work measured 204 to 248 ms alone and 420 ms under full-suite load, so its bound stands.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the BOT-188 leaf holds the default turn and the playbook validator passes
- [x] `npm test` in `K/runtime` prints no failed test and the playbook validator prints `PASS`: `Tests  1935 passed (1935)` twice, and `PASS ... violations=0 warnings=0`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance criteria**: See `acceptance-criteria.md`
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

A blocked task is marked `[B]` with its blocker on the same line, and the packet does not close while one stands.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: `rg -c "^\| REQ-" spec.md` prints 11
- [x] CHK-002 [P0] Technical approach defined in plan.md: `rg -n "^## 3. ARCHITECTURE" plan.md` prints one line
- [x] CHK-003 [P1] Dependencies available: `ls K/runtime/node_modules/.bin/vitest` prints the path
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `npm run typecheck` in `K/runtime` exits 0 [EVIDENCE: exit 0 from the final state, 2026-12-08]
- [x] CHK-011 [P0] `node --check .skilled/bin/bots.cjs` exits 0 [EVIDENCE: exit 0, 2026-12-08]
- [x] CHK-012 [P1] The named-terminal path keeps its not-installed result: the not-installed test passes
- [x] CHK-013 [P1] `ui-window.ts` keeps its module header and numbered sections: `rg -n "^// [0-9]\. " K/runtime/lib/ui-window.ts` prints three lines
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every row of `acceptance-criteria.md` has its verification run [EVIDENCE: acceptance-criteria.md - every row Met with observed output, Closeable: Yes]
- [x] CHK-021 [P0] The default in-place case passes in `tests/ui-window.vitest.ts`
- [x] CHK-022 [P1] Each named terminal and the not-installed case pass
- [x] CHK-023 [P1] tmux, SSH and no TTY with a named terminal run in place
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No secret is carried: the carried-env test that leaves `SECRET_TOKEN` out still passes
- [x] CHK-031 [P0] An unknown `--terminal` is still refused: the parse test reads `--terminal takes ghostty, wezterm, kitty, terminal, here`
- [x] CHK-032 [P1] Every window argv is still a word list for a spawn with no shell: the argv tests pass unchanged
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` all name the reason `the current terminal`
- [x] CHK-041 [P1] `ui-window.ts` comments name no spec, phase, task or finding id
- [x] CHK-042 [P2] `USER-GUIDE.md` names `--terminal` and `--nerd-font`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files live in the session scratchpad or `scratch/` only
- [x] CHK-051 [P1] `scratch/` holds no file this phase made
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-08
<!-- /ANCHOR:summary -->

---
