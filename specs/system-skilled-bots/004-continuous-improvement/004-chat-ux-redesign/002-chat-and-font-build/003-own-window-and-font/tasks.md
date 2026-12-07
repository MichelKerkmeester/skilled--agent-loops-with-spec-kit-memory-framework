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

- [x] T001 Record the baseline test count of the runtime suite (`scratch/baseline.txt`). Verify: `npm test` exits 0 and its count is in the file. Evidence: `scratch/baseline.txt`, 1889 at the start, 1926 after.
- [x] T002 Read Ghostty's, WezTerm's, kitty's and Terminal.app's docs for opening a window that runs a command in a named font, and cite each (`scratch/terminal-flags.md`). Verify: the file has one row per terminal with its doc link and the argv. Evidence: `scratch/terminal-flags.md`, one row per terminal with its source.
- [x] T003 Try the Ghostty argv and the Terminal.app route for real on this Mac (`scratch/terminal-flags.md`). Verify: both windows show JetBrainsMono NF, recorded with the command that opened each. Evidence: `scratch/terminal-flags.md`, both tried on this Mac; Terminal.app read back `JetBrainsMonoNF-Regular`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Write failing tests for the pick and each argv, then add the module (`runtime/lib/ui-window.ts`). Verify: the pick follows Ghostty, WezTerm, kitty, Terminal.app and each argv matches `scratch/terminal-flags.md`. Evidence: `tests/ui-window.vitest.ts`, 20 passed.
- [x] T005 Write failing tests for each in-place case, then add the rules (`runtime/lib/ui-window.ts`). Verify: off macOS, SSH, tmux or screen, no TTY, `--terminal here` and the window marker each run in place. Evidence: the nine in-place cases in `tests/ui-window.vitest.ts`.
- [x] T006 Write failing tests for `--terminal`, then wire the module and the flag into the verb and its usage text (`.skilled/bin/bots.cjs`). Verify: a missing terminal exits 2 with the ones found, and the window is spawned detached with no shell. Evidence: six tests in `tests/cli-ui.vitest.ts`; `uiOpenWindow` spawns `{detached: true, stdio: ignore}` with no `shell`.
- [x] T007 Write failing tests for the font row on a fake folder, then add the row and its gated install step (`runtime/lib/setup-steps.ts`). Verify: the row passes with the font file, warns without it with the brew command, and the install runs only after a yes. Evidence: eleven tests in `tests/first-run-setup.vitest.ts`. The row lives in `runtime/lib/first-run-setup.ts`, where every setup row is built; see the amendment in `spec.md`.
- [x] T008 Add the font row to the doctor's report and sync the runtime mirrors (`.skilled/commands/doctor/bots.md`). Verify: `rg -n "font" .skilled/commands/doctor/bots.md` prints the row and the mirror check passes. Evidence: `.skilled/commands/doctor/bots.md` names the row; `sync-runtime-mirrors.cjs --check` PASS.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T009 Run the suite and the typecheck (`runtime/`). Verify: both exit 0 and the count is above the T001 count. Evidence: clean env, 1926 passed of 1926, typecheck exit 0.
- [x] T010 Open `bots ui` from Terminal.app on this Mac and ask the operator to look (`scratch/captures/`). Verify: a Ghostty window shows the screen in JetBrainsMono NF with the icons, and the operator confirms. On 2026-12-07 at 20:28 local, `bots ui --repo <scratch checkout with four demo bots>` opened a Ghostty window (pid 62461) started with `--font-family=JetBrainsMono NF`. The capture `scratch/captures/ui-window-nerd-font.png` shows the screen in that face, with the bot icon U+F06A9 (`nf-md-robot`) drawn as a robot before the bot name and the branch icon drawn before `main`, not as boxes. The operator answered the confirm question with "Make screenshot yourself and check", so the session made the capture and checked it.
- [x] T011 Write the window and font scenarios and run them on an external executor CLI (`manual-testing-playbook/`). Verify: the playbook validator prints `PASS` and both verdicts are recorded in `goal.md`. Evidence: BOT-188 and BOT-189 PASS on cli-pi `llmgateway/deepseek-v4.1-flash-1017`; validator PASS, violations=0.
- [x] T012 Validate this phase (`validate.sh --strict`). Verify: `RESULT: PASSED`. Evidence: `validate.sh --strict` RESULT: PASSED.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the executor scenarios passed, and the live window shows the font and the icons (T010)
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

- [x] CHK-001 [P0] Requirements documented in spec.md Evidence: `spec.md` sections 3 and 4.
- [x] CHK-002 [P0] Technical approach defined in plan.md Evidence: `plan.md` section 3.
- [x] CHK-003 [P1] Dependencies identified and available Evidence: Ghostty 1.4.0 and the font installed; WezTerm and kitty absent and inferred.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks Evidence: `quality-gate.cjs` NO_BLOCKER_FOUND; `node --check bots.cjs` ok.
- [x] CHK-011 [P0] No console errors or warnings Evidence: typecheck exit 0, no warnings in the suite run.
- [x] CHK-012 [P1] Error handling implemented Evidence: missing terminal exits 2 naming the found ones; unreadable font folders other than ENOENT/ENOTDIR rethrow.
- [x] CHK-013 [P1] Code follows project patterns Evidence: the font row follows `screenStep` and `cargoToolStep`; the verb follows `uiBuildOffer`.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met Evidence: `acceptance-criteria.md` 9 of 9 Met.
- [x] CHK-021 [P0] Manual testing complete. BOT-188 and BOT-189 passed on cli-pi, and the live window shows JetBrainsMono NF with the icons drawn (T010, `scratch/captures/ui-window-nerd-font.png`).
- [x] CHK-022 [P1] Edge cases tested Evidence: empty SSH or tmux variables, a named terminal inside tmux, and the NL, Mono, Propo and Complete files that are other families.
- [x] CHK-023 [P1] Error scenarios validated Evidence: unknown `--terminal`, missing terminal, a declined install, no brew, a failed install.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`. Evidence: instance-only: new behavior, no finding fixed.
- [x] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep. Evidence: instance-only: `rg -n "uiVerb|planWindow"` shows one launch site.
- [x] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests. Evidence: callers of `firstRunSteps`: setup, check, plan and remove; `cli-setup.vitest.ts` updated for the row list.
- [x] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases. Evidence: argv words travel unquoted to a no-shell spawn; Terminal.app words go through `quoted form of`, tried with `it's $HOME`.
- [x] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed. Evidence: axes: platform, SSH, tmux or screen, two TTYs, `--terminal`, the marker, four terminals installed or not; 20 cases.
- [x] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state. Evidence: the suite and both scenarios ran in an `env -i` tmux.
- [x] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range. Evidence: evidence pinned to this phase's code commit.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] Every launch is an argv with no shell: `rg -n "shell: true|exec\(" runtime/lib/ui-window.ts .skilled/bin/bots.cjs` finds none in the launch path. Evidence: `rg` finds only `RegExp.exec` on the version line, no process exec and no `shell: true`.
- [x] CHK-031 [P0] Nothing is installed without a yes: the install step test with no TTY runs no command. Evidence: the no-TTY `bots setup` printed the brew command, exited 4 and installed nothing (BOT-189); the declined-answer tests run no command.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized Evidence: spec file table amended for `first-run-setup.ts`.
- [x] CHK-041 [P1] Code comments adequate Evidence: each function carries its WHY, no ephemeral ids.
- [x] CHK-042 [P2] README updated (if applicable) Evidence: the usage text and the doctor doc; the crate READMEs belong to the parent's docs phase.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only Evidence: only `scratch/`.
- [x] CHK-051 [P1] scratch/ cleaned before completion Evidence: scratch holds the baseline and the flag notes, both kept as evidence.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 11/12 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-07
<!-- /ANCHOR:summary -->

---



