---
title: "Implementation Summary: Phase 4: terminal-agnostic-launch"
description: "Plain bots ui now draws the screen in the terminal it was started in, whatever that terminal is, and a window opens only when --terminal names Ghostty, WezTerm, kitty or Terminal.app."
trigger_phrases:
  - "terminal agnostic launch implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/005-tellurion-picks/004-terminal-agnostic-launch"
    last_updated_at: "2026-12-08T10:00:00Z"
    last_updated_by: "close-out"
    recent_action: "Fixed the review gate's two suggestions and the inherited suite failure, and closed the phase"
    next_safe_action: "None; this is the last phase of the Tellurion picks parent"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts"
      - ".skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts"
      - ".skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts"
      - ".skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-terminal-agnostic-launch"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 004-terminal-agnostic-launch |
| **Completed** | 2026-12-08 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Plain `bots ui` now draws the screen in the terminal you typed it in, iTerm, Orca or any other, where it used to open a new window in the first installed of Ghostty, WezTerm, kitty and Terminal.app. `bots ui --terminal ghostty` and the other three names still open that terminal's window in JetBrainsMono Nerd Font.

### Phase 4: terminal-agnostic-launch

You keep the app, font and layout you chose. Your own terminal's font decides how the screen looks, so `--nerd-font` stays the switch for the icons and now reaches the screen in place as well. A window opens only when you name a terminal, and a named terminal still runs in place inside tmux or screen, over SSH, without a TTY, off macOS or inside a window `bots ui` opened. A named terminal that is not installed still exits 2 with `ui-terminal-missing` and the terminals it found. A name that is not one of the terminals, which the CLI refuses before the pick, now reads `unknown terminal` when a caller hands it straight to `planWindow`, instead of claiming it asked for the current terminal.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` | Modified | The in-place default with the reason `the current terminal`, the `unknown terminal` result, the module header and the `planWindow` doc comment |
| `.skilled/bin/bots.cjs` | Modified | The `bots ui` usage and help lines say the default runs in the current terminal and `--terminal <name>` opens a window |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts` | Modified | The default, `here`, the unknown name, each named terminal, not-installed, and the in-place reasons with a named terminal |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modified | `--nerd-font` reaches the in-place screen with no `--terminal` |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modified | The step-line case lets its host session dispatch the claude stub |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/ui-own-window.md` | Modified | BOT-188 states the new default and runs a default turn |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modified | The BOT-188 heading and index row |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/setup-font-row.md` | Modified | Its overview no longer says the screen always opens its own window |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modified | Where the screen draws and what `--terminal` and `--nerd-font` do |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` | Modified | The run section says where the verb draws the screen; no crate source changed |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The pick changed first, in `planWindow`, then the help text, the tests and the docs, then the typecheck, the three named test files, the playbook validator and the full suite. The full suite then printed `Tests  2 failed | 1932 passed (1934)`, one failure inherited and one a timing read. The review gate returned APPROVED with an advisory score of 93/100, no P0 or P1 and two P2 suggestions. On the operator's "leave nothing open" both suggestions and the inherited failure were fixed before close:

1. `tests/cli-ui.vitest.ts:551` ran `bots ui` with no TTY, so it would pass under the old window default too, because a named terminal without a TTY also runs in place. Its name now claims only that `--nerd-font` reaches the in-place screen with no `--terminal`, which is what it proves. The default itself is proven by the pure cases in `tests/ui-window.vitest.ts`.
2. `lib/ui-window.ts` answered an unknown terminal name passed straight to `planWindow` with in-place and the reason `the current terminal`, a reason that belongs to a request with no name. It now returns in place with the reason `unknown terminal`. The `not-installed` shape does not fit, because its `terminal` field holds only a known terminal. `tests/ui-window.vitest.ts:52` covers it, and failed against the old line as a negative control.
3. The step-line case in `tests/cli-chat.vitest.ts` failed with `expected 1 to be +0` before this phase. The send exited 1 with `paced › failed: recursion-guard-ancestry`: the case's bot runs `cli-claude-code`, the stub that writes Claude Code's event types, and goes through the CLI. The recursion guard there reads the real process tree, which holds a `claude` ancestor whenever the suite starts from a Claude Code session, and refuses a nested dispatch of the same kind. The guard was right and the case was wrong: every in-process claude case pins the ancestry read empty, and this case had no such pin. Started outside the Claude process tree, the unchanged case passed. The fix gives that case's bot world `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1`, the guard's own switch for a host session that dispatches its own kind, which relaxes only the ancestry and session-env layers, never the stack or lineage layers.

The runner case "spends under 2 seconds of its own work before dispatch" read 2727 ms once under full-suite load and passed alone. It measures the wall time between the run's `started` and `dispatching` events. That span measured 204 to 248 ms in three solo runs and 420 ms inside a full-suite run, and the case passed in three later full runs, so no defect was found and its bound stands. What made the one 2727 ms read is not confirmed; host load from other work running at the time is the likely cause.

Deviation from the plan: the plan named no change to `cli-chat.vitest.ts`; the operator added it, and the two P2 fixes, on 2026-12-08, and `spec.md` records all three in its scope. The skill documents updated are the four leaves and guides listed above; no further skill document needed a change for the fixes. The screen is a terminal UI, so there is no browser test; the BOT-188 default turn at a pseudo-terminal and the CLI tests stand in for it. Next: none, this is the last phase of the Tellurion picks parent.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The current terminal is the default, not a window in the OS default terminal | The operator chose it on 2026-12-08: the screen belongs where it was asked for, and a window takes the operator to another app. |
| The CLI still calls `planWindow` for every value but `here` | The one pure function decides every case, so the default is the tested rule and not a branch in the CLI. |
| An unknown name returns in place with `unknown terminal`, not `not-installed` | `not-installed` names a known terminal and the ones found; an unknown name is neither, and the CLI already refuses it with exit 2 before the pick. |
| The inherited failure was fixed in the test, by the guard's host-session switch | The guard refusing a nested `claude` dispatch from a Claude Code session is the behavior it exists for; the case's dependence on the host's process tree was the defect. |
| The runner timing bound stayed at 2 seconds | Its measured span is 204 to 420 ms, a fifth of the bound, and no slow step was found to fix. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Review gate (post-execution) | APPROVED, advisory score 93/100, no P0 or P1; the two P2 suggestions are fixed as listed above |
| `npm run typecheck` in the runtime | PASS: exit 0 |
| `npx vitest run --no-coverage tests/ui-window.vitest.ts tests/cli-ui.vitest.ts tests/suite-shape.vitest.ts` | PASS: `Test Files  3 passed (3)`, `Tests  63 passed (63)` |
| `npx vitest run --no-coverage tests/cli-chat.vitest.ts` from a Claude Code session | PASS: `Tests  23 passed (23)`; before the fix the step-line case failed with `recursion-guard-ancestry` |
| `npm test` in the runtime, run twice | PASS both times: `Test Files  102 passed (102)`, `Tests  1935 passed (1935)`, exit 0, in 484 s and 580 s |
| `node --check .skilled/bin/bots.cjs` | PASS: exit 0 |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS: `scenarios=165 categories=19 ... violations=0 warnings=0`, exit 0 |
| `rg -n -i 'first installed' .skilled/skills/system-skilled-bots --glob '*.md'` | PASS: printed nothing, exit 1 |
| `acceptance-criteria.md` | 11 criteria, 11 Met, none waived or superseded; tasks.md checklist P0 8/8, P1 10/10, P2 1/1 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No icons in place by default.** A terminal app cannot set its own font, so the screen in place draws its plain glyphs unless you pass `--nerd-font` in a terminal that already uses a Nerd Font. For the icons without changing your terminal, run `bots ui --terminal ghostty`, or another installed terminal, to open a window in JetBrainsMono Nerd Font.
2. **The runner timing case reads wall time.** Its bound is about five times the span measured under load, so heavy host load can still push one read past it, as it did once; rerun the file alone before reading such a failure as a slow runner.
<!-- /ANCHOR:limitations -->
