---
title: "Acceptance Criteria: Phase 4: terminal-agnostic-launch"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "terminal agnostic launch acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/004-terminal-agnostic-launch"
    last_updated_at: "2026-12-08T10:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Verified every criterion and closed the phase"
    next_safe_action: "None; the phase is closed"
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
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: terminal-agnostic-launch

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `004-terminal-agnostic-launch`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-08
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given darwin, both TTYs and Ghostty installed, When `planWindow` runs with no `--terminal` value, Then it returns `{ kind: 'in-place', reason: 'the current terminal' }` | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes its default case. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; the default cases are `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:40` (every terminal installed) and `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:44` (none installed), each asserting `{ kind: 'in-place', reason: 'the current terminal' }` | Met | - |
| AC-002 | REQ-002 | Given the same desktop, When `planWindow` runs with `--terminal here`, Then it returns an in-place plan | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes its `--terminal here` case. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:48` asserts `{ kind: 'in-place', reason: '--terminal here' }` | Met | - |
| AC-003 | REQ-003 | Given each of Ghostty, WezTerm, kitty and Terminal.app installed, When `planWindow` names it, Then it returns a `window` plan for it whose argv carries the font and ends `--terminal here --nerd-font` | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes the four named-terminal cases. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; the four named-terminal cases are `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:58` (Ghostty), `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:87` (WezTerm), `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:106` (kitty) and `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:116` (Terminal.app), each argv ending `--terminal here --nerd-font` | Met | - |
| AC-004 | REQ-004 | Given kitty is not installed, When `planWindow` names kitty, Then it returns `not-installed` with the terminals found | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes its not-installed case. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:162` asserts `not-installed` for kitty with `found: ['ghostty', 'terminal']`, and `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:170` asserts `found: []` | Met | - |
| AC-005 | REQ-005 | Given a named terminal, When the request is inside tmux, over SSH or without a TTY, Then `planWindow` returns in place | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes the in-place cases with a named terminal. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; the case table at `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:175` runs a named Ghostty in place off macOS, over SSH, inside tmux or screen, without a TTY and inside an opened window, and `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:193` covers tmux with the terminal not installed | Met | - |
| AC-006 | REQ-006 | Given a stand-in screen binary, When `bots ui --nerd-font` runs with no `--terminal`, Then the binary's arguments hold `--nerd-font` | `npx vitest run --no-coverage tests/cli-ui.vitest.ts` passes its default nerd-font case. Observed 2026-12-08: `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` printed `Test Files  3 passed (3)` and `Tests  63 passed (63)`; `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:551`, now named `passes --nerd-font through to the in-place screen with no --terminal`, asserts exit 7 and `--nerd-font` in the stand-in binary's arguments | Met | - |
| AC-007 | REQ-007 | Given the CLI, When `node .skilled/bin/bots.cjs --help` prints, Then its `ui` lines say the default runs in this terminal and `--terminal <name>` opens a window | `node .skilled/bin/bots.cjs --help \| rg -n 'current terminal\|opens a new window'`. Observed 2026-12-08: `node .skilled/bin/bots.cjs --help` exited 0, and the search printed line 169 `the screen draws in the current terminal, whatever it is, and --terminal here does the same;` and line 171 `--terminal ghostty, wezterm, kitty or terminal opens a new window of that terminal on macOS`, printed from `.skilled/bin/bots.cjs:203` and `.skilled/bin/bots.cjs:205` | Met | - |
| AC-008 | REQ-008 | Given the skill docs, When they are searched for a default window, Then none says plain `bots ui` opens a new window and BOT-188 holds a default turn, and the playbook validator passes | `rg -n -i 'first installed' .skilled/skills/system-skilled-bots --glob '*.md'` prints no default-window claim; `validate-playbook-package.cjs --package system-skilled-bots` prints PASS with violations=0. Observed 2026-12-08: `rg -n -i 'first installed' .skilled/skills/system-skilled-bots --glob '*.md'` printed nothing and exited 1; `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/ui-own-window.md:118` holds the default turn expecting `default: exit=7`; the validator printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=165 categories=19 operator=159 routing_gold_excluded=6 violations=0 warnings=0` and exited 0 | Met | - |
| AC-009 | REQ-009 | Given `ui-window.ts`, When its comments are read, Then the header states the in-place default and no comment names a spec, phase, task or finding id | `sed -n '1,12p' .skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` and `rg -n 'REQ-\|AC-\|T0[0-9]\|specs/' .skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` prints nothing. Observed 2026-12-08: `sed -n '1,12p'` shows the header opening `` `bots ui` draws the screen in the terminal it was started in, whatever that terminal is `` and saying a new window opens only when `--terminal` names a terminal; the header is `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts:5`; the id search printed nothing and exited 1 | Met | - |
| AC-010 | REQ-010 | Given a desktop with TTYs and every terminal installed, When `planWindow` runs with `--terminal xterm`, Then it returns `{ kind: 'in-place', reason: 'unknown terminal' }` | `npx vitest run --no-coverage tests/ui-window.vitest.ts` passes its unknown-name case. Observed 2026-12-08: `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:52` passed in the 63-test run above; with the old line restored as a negative control the same case failed (`Tests  1 failed \| 22 passed (23)`), and the fix is `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts:203` | Met | - |
| AC-011 | REQ-011 | Given the suite run from a Claude Code session, When `npm test` runs in the runtime, Then its summary shows no failed test | `npm test` in `K/runtime`, twice. Observed 2026-12-08: both runs printed `Test Files  102 passed (102)` and `Tests  1935 passed (1935)` and exited 0 (484 s and 580 s); `npx vitest run --no-coverage tests/cli-chat.vitest.ts` printed `Tests  23 passed (23)`, with the step-line case at `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:612` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every criterion is Met with the evidence observed on 2026-12-08 after the review gate's two suggestions and the inherited suite failure were fixed, and no row is waived or superseded.
<!-- /ANCHOR:closure -->
