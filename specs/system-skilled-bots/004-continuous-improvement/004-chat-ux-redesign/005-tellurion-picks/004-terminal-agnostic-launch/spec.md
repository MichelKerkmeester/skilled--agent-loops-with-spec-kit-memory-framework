---
title: "Feature Specification: Phase 4: terminal-agnostic-launch"
description: "Plain bots ui opens a new window in the first installed of Ghostty, WezTerm, kitty and Terminal.app on a macOS desktop, so the screen never draws in the terminal the operator typed it in. This phase makes the current terminal the default and opens a window only when --terminal names one."
trigger_phrases:
  - "terminal agnostic launch"
  - "phase 4 terminal agnostic launch"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 4: terminal-agnostic-launch

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-08 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 003-focus-and-health-page |
| **Successor** | None |
| **Handoff Criteria** | `npm run typecheck` and `npm test` green in the runtime, the playbook package validator prints PASS with violations=0, and strict validation of this folder passes |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the Tellurion picks parent. The operator added it on 2026-12-08: plain `bots ui` draws in whatever terminal it was started in, the way herdr does, and a window in a particular terminal opens only when the operator names that terminal.

**Scope Boundary**: the window choice of `bots ui` only. The screen binary, its flags and the Rust crate under `runtime/bots-tui/` do not change.

**Dependencies**:
- `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts`, the pure window pick
- `.skilled/bin/bots.cjs`, whose `uiVerb` calls the pick and passes `--nerd-font` on

**Deliverables**:
- The in-place default in `planWindow`, with its tests
- The `bots ui` help text and the docs and playbook leaves that describe where the screen opens
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
On a macOS desktop with TTYs, plain `bots ui` opens a new window in the first installed of Ghostty, WezTerm, kitty and Terminal.app, so an operator who typed it in iTerm, Orca or any other terminal loses the screen to another app. The operator wants the screen in the terminal they are in, whatever that terminal is.

### Purpose
Plain `bots ui` and `bots ui --terminal here` draw the screen in the current terminal, and `--terminal ghostty|wezterm|kitty|terminal` still opens that terminal's window in JetBrainsMono Nerd Font.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ rg -n "found\[0\]|TERMINALS = " .skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts
19:export const TERMINALS = ['ghostty', 'wezterm', 'kitty', 'terminal'] as const;
196:  const chosen = named ?? found[0];

$ rg -n "if \(parsed.options.terminal !== 'here'\)|nerd-font'\] === true" .skilled/bin/bots.cjs
3814:  if (parsed.options.terminal !== 'here') {
3839:  if (parsed.options['nerd-font'] === true) args.push('--nerd-font');

$ tsx scratchpad/plan-default.ts   # planWindow on darwin, both TTYs, Ghostty and Terminal.app installed
--terminal (none): window ghostty
--terminal here: in-place (--terminal here)
--terminal terminal: window terminal
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Return an in-place plan with the reason `the current terminal` from `planWindow` when `--terminal` has no value, and keep the named-terminal window path with its not-installed result and its Nerd Font flags
- Keep `--nerd-font` reaching the screen in place, so the in-place default never drops a flag the operator passed
- Rewrite the `bots ui` help text in `.skilled/bin/bots.cjs` to say the default runs in the current terminal and `--terminal <name>` opens a window
- Update the module header and the `planWindow` doc comment in `ui-window.ts`, and the docs and playbook leaves that say `bots ui` opens a window by default
- Update `ui-window.vitest.ts` and `cli-ui.vitest.ts` so the default runs in place and each named terminal still opens

Added on the operator's "leave nothing open" (2026-12-08), after the review gate:
- Rename the `cli-ui.vitest.ts` default case so it claims only that `--nerd-font` reaches the in-place screen, because a run with no TTY would pass under the old default too
- Return in place with the reason `unknown terminal` from `planWindow` for a `--terminal` name that is not one of the terminals, where it said `the current terminal`, with a `ui-window.vitest.ts` case
- Fix the `cli-chat.vitest.ts` step-line case that failed before this phase: its claude-stub bot ran through the CLI, whose recursion guard reads the real process tree and refuses a `cli-claude-code` dispatch when the suite runs inside a Claude Code session

### Out of Scope
- The Rust crate under `runtime/bots-tui/` - the screen's flags and drawing do not change
- An OS default terminal pick - the operator chose the current terminal over a window in the OS default terminal
- Font detection in place - the operator's own terminal font decides, and `--nerd-font` stays the switch for the icons

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` | Modify | In-place default with no `--terminal` value, header and doc comment |
| `.skilled/bin/bots.cjs` | Modify | The `bots ui` usage and help lines |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts` | Modify | Default in place, each named terminal opens, not-installed, tmux, SSH and no TTY in place |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | `--nerd-font` reaches the in-place screen with no `--terminal` |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modify | The step-line case lets its host session dispatch the claude stub (operator addition) |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/ui-own-window.md` | Modify | BOT-188 states the new default and adds a default turn |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modify | The BOT-188 summary lines and index row |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/setup-font-row.md` | Modify | Its overview no longer says the screen always opens its own window |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | Where the screen draws and what `--terminal` and `--nerd-font` do |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | Modify | The run section says where the verb draws the screen; no crate source changes |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `planWindow` with `terminal: undefined` on darwin with both TTYs and Ghostty installed returns `{ kind: 'in-place', reason: 'the current terminal' }` |
| REQ-002 | `planWindow` with `terminal: 'here'` returns an in-place plan |
| REQ-003 | `planWindow` with each of `ghostty`, `wezterm`, `kitty` and `terminal` named and installed returns a `window` plan for that terminal whose argv carries the font flag and ends `--terminal here --nerd-font` |
| REQ-004 | `planWindow` with a named terminal that is not installed returns `not-installed` with the terminals found |
| REQ-005 | `planWindow` with a named terminal returns in place inside tmux, over SSH and without a TTY |
| REQ-006 | `bots ui --nerd-font` with no `--terminal` passes `--nerd-font` to the screen binary |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-007 | `bots --help` says plain `bots ui` runs in the current terminal and `--terminal <name>` opens a window |
| REQ-008 | No doc or playbook leaf under the skill says plain `bots ui` opens a new window, and BOT-188 runs a default turn that exits 7 at a pseudo-terminal |
| REQ-009 | `ui-window.ts` comments name no spec, phase, task or finding id, and its header no longer says `bots ui` opens a new window because a terminal cannot pick its font |
| REQ-010 | `planWindow` with a `--terminal` name that is not one of the terminals, on a desktop with TTYs, returns `{ kind: 'in-place', reason: 'unknown terminal' }` |
| REQ-011 | `npm test` in the runtime prints a summary with no failed test, the step-line case of `cli-chat.vitest.ts` included, when the suite runs inside a Claude Code session |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` passes with a case for the in-place default
- **SC-002**: `npm test` in the runtime prints a summary with no failed test, and the playbook package validator prints `PASS` with `violations=0`
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `uiVerb` in `.skilled/bin/bots.cjs` calls `planWindow` for every value but `here` | If it skipped the pick for no value, the default would bypass the tested rule | Keep the CLI calling the pick, so the one pure function decides every case |
| Risk | An operator used to the window loses the Nerd Font icons in place | Low | The help text and the user guide name `--terminal ghostty` for the window and `--nerd-font` for the icons in a Nerd Font terminal |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no `--terminal` value runs in place with the reason `the current terminal`, before any app probe.
- Maximum input: a named terminal inside tmux, over SSH or without a TTY still runs in place, because those reasons are checked first.
- Failure path: a named terminal that is not installed still exits 2 with `bots: ui-terminal-missing: <name> is not installed; found <list>`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 8/25 | One pure function, one help block, two test files and four docs |
| Risk | 6/25 | A default changes for every desktop operator; no payload or crate change |
| Research | 3/20 | The flow was read in `ui-window.ts` and `uiVerb` |
| **Total** | **17/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator chose the current terminal over a window in the OS default terminal on 2026-12-08.
<!-- /ANCHOR:questions -->

---
