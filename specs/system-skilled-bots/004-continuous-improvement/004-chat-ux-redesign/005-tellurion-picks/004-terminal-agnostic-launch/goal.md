---
title: "Goal: Phase 4: terminal-agnostic-launch"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "packet goal"
  - "durable directive"
  - "completion criteria"
  - "goal binding"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/004-terminal-agnostic-launch"
    last_updated_at: "2026-12-08T09:15:00Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Nothing left to run"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-terminal-agnostic-launch"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Goal: Phase 4: terminal-agnostic-launch

<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Plain `bots ui` draws the screen in the terminal the operator typed it in, and opens a window only when `--terminal` names one.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The current terminal is the default. A window in the OS default terminal is not used, as the operator chose on 2026-12-08. |
| D2 | The screen binary, its flags and the Rust crate under `runtime/bots-tui/` do not change. |
| D3 | With no `--terminal` value, or with `--terminal here`, the screen runs in place. |
| D4 | `--terminal` with `ghostty`, `wezterm`, `kitty` or `terminal` opens that terminal's window in JetBrainsMono Nerd Font when it is installed. A named terminal that is not installed still exits 2 with `ui-terminal-missing`. |
| D5 | A named terminal runs in place inside tmux, over SSH and without a TTY. |
| D6 | A name outside the four terminals returns in place with the reason `unknown terminal`. |
| D7 | `--nerd-font` reaches the screen in place, and it stays the switch for icons. Font detection in place is out of scope, because the operator's own terminal font decides how the screen looks. |
| D8 | The step-line case of `cli-chat.vitest.ts` lets its host session dispatch the claude stub. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] From `.skilled/skills/system-skilled-bots/runtime`, `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` reports `Tests  63 passed (63)` with no failed test.
- [x] From `.skilled/skills/system-skilled-bots/runtime`, `npm test` exits 0, and its summary reports no failed test, with the step-line case of `tests/cli-chat.vitest.ts` included.
- [x] `node .skilled/bin/bots.cjs --help | rg -n 'current terminal|opens a new window'` prints the two `ui` lines, one saying the screen draws in the current terminal and one saying `--terminal` opens a new window.
- [x] `rg -n -i 'first installed' .skilled/skills/system-skilled-bots --glob '*.md'` prints nothing and exits 1.
- [x] `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0`.
- [x] `rg -n 'REQ-|AC-|T0[0-9]|specs/' .skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` prints nothing and exits 1.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

The evidence is the result recorded in the phase's acceptance criteria and implementation summary, observed on 2026-12-08. No command was run again for this goal.

| Item | State | Evidence |
|------|-------|----------|
| No `--terminal` returns the in-place plan (AC-001) | Done | `acceptance-criteria.md` AC-001: the three-file vitest run printed `Tests  63 passed (63)`. Default cases at `ui-window.vitest.ts:40` and `ui-window.vitest.ts:44`. |
| `--terminal here` runs in place (AC-002) | Done | AC-002: the same run, case at `ui-window.vitest.ts:48`. |
| Each named terminal opens its own window (AC-003) | Done | AC-003: the same run, cases at `ui-window.vitest.ts:58`, `:87`, `:106` and `:116`. |
| A named terminal that is not installed returns `not-installed` (AC-004) | Done | AC-004: the same run, cases at `ui-window.vitest.ts:162` and `ui-window.vitest.ts:170`. |
| A named terminal runs in place inside tmux, over SSH and without a TTY (AC-005) | Done | AC-005: the same run, case table at `ui-window.vitest.ts:175` and tmux case at `ui-window.vitest.ts:193`. |
| `--nerd-font` reaches the in-place screen (AC-006) | Done | AC-006: `cli-ui.vitest.ts:551`, named `passes --nerd-font through to the in-place screen with no --terminal`. |
| `bots --help` names the current terminal and `--terminal` (AC-007) | Done | AC-007: `bots.cjs --help` exited 0, and the search printed help lines 169 and 171. |
| Docs and playbook stop saying the screen opens a window by default (AC-008) | Done | AC-008: the `first installed` search printed nothing and exited 1. The validator printed `PASS ... violations=0 warnings=0`, exit 0. The default turn is at `ui-own-window.md:118`. |
| `ui-window.ts` header states the in-place default, with no spec or task ids (AC-009) | Done | AC-009: the header is at `ui-window.ts:5`, and the id search printed nothing and exited 1. |
| An unknown name returns in place with `unknown terminal` (AC-010) | Done | AC-010: `ui-window.vitest.ts:52` passed in the three-file run. With the old line restored, the case failed with `Tests  1 failed \| 22 passed (23)`. |
| `npm test` shows no failed test, the step-line case included (AC-011) | Done | AC-011: `npm test` ran twice, each with `Tests  1935 passed (1935)` and exit 0, in 484 s and 580 s. The step-line case passed at `cli-chat.vitest.ts:612`. |

### Deviations and findings

| Item | Note |
|------|------|
| No icons in place by default | A terminal app cannot set its own font. The screen in place draws plain glyphs unless the operator passes `--nerd-font` in a terminal that already uses a Nerd Font (`implementation-summary.md`, Known Limitations). |
| The step-line failure was in the test | The case failed before this phase because its dispatch ran through the recursion guard inside a Claude Code session. The guard refused a nested dispatch of the same kind, as it should. The case now lets its host session dispatch the stub (`implementation-summary.md`, How It Was Delivered). |
| One slow runner timing read | The runner case that bounds its own work before dispatch read 2727 ms once under full-suite load. The cause is not confirmed, and the bound stayed at 2 seconds (`implementation-summary.md`, How It Was Delivered). |
<!-- /ANCHOR:log -->
