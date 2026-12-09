---
title: "Acceptance Criteria: The bots screen in its own window in JetBrainsMono Nerd Font"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "own window and font acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font"
    last_updated_at: "2026-12-07T15:20:44Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-own-window-and-font"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: The bots screen in its own window in JetBrainsMono Nerd Font

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/002-chat-and-font-build/003-own-window-and-font
**Level:** 2
**Status:** Complete
**Date:** 2026-12-07
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given Ghostty installed and a desktop TTY, When `bots ui` runs, Then the argv starts Ghostty in `JetBrainsMono NF` running `bots ui --terminal here --nerd-font` and the verb exits 0 | .skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:39, .skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:558. `tests/ui-window.vitest.ts` "opens Ghostty in the font with the marker and the caller PATH" passes; `uiOpenWindow` returns 0 in `cli-ui.vitest.ts`; live, `bots ui` printed `opened the screen in a new ghostty window` and exited 0. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. | Met | - |
| AC-002 | REQ-002 | Given each of the four terminals as the first one found, When the argv is built, Then it matches the flags cited from that terminal's docs | .skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:67, .skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:85, .skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:94. four argv tests in `tests/ui-window.vitest.ts` pass, each matching its row in `scratch/terminal-flags.md`; Ghostty and Terminal.app tried live, WezTerm and kitty from their docs | Met | - |
| AC-003 | REQ-003 | Given each in-place case, When `bots ui` runs, Then it runs the binary in place as today | .skilled/skills/system-skilled-bots/runtime/tests/ui-window.vitest.ts:133, .skilled/skills/.state/vibe-runs/c002-003-188-189/188.log:2. nine in-place tests in `tests/ui-window.vitest.ts` pass; BOT-188 turns 1, 2, 4 and 5 exit 7 on the cli-pi run. Superseded on 2026-12-08 by the operator's choice: plain `bots ui` now runs in place, and the window opens with `--terminal <name>`, built in `005-tellurion-picks/004-terminal-agnostic-launch`. | Met | - |
| AC-004 | REQ-004 | Given a font folder with and without the font, When `bots setup --check --json` runs, Then the `font` row passes, or warns with the brew command | .skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1956, .skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1966, .skilled/skills/.state/vibe-runs/c002-003-188-189/189.log:3. five font-row tests in `tests/first-run-setup.vitest.ts` pass; on this Mac the row reads `"state": "done"`; BOT-189 read `missing brew install --cask font-jetbrains-mono-nerd-font` and `done` | Met | - |
| AC-005 | REQ-005 | Given the runtime suite, When `npm test` and `npm run typecheck` run, Then both exit 0 | scratch/baseline.txt:10. clean env: 102 files, 1926 passed of 1926, typecheck exit 0 | Met | - |
| AC-006 | REQ-006 | Given `--terminal kitty` with no kitty, When `bots ui` runs, Then it exits 2 and names the terminals found | .skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:581, .skilled/skills/.state/vibe-runs/c002-003-188-189/188.log:9. `cli-ui.vitest.ts` "exits 2 naming the terminals found" passes; BOT-188 turn 6 printed `ui-terminal-missing: kitty is not installed; found ghostty, terminal` and `missing: exit=2` | Met | - |
| AC-007 | REQ-007 | Given no TTY, When the install step runs, Then it runs nothing and says what it would run | .skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts:1997, .skilled/skills/.state/vibe-runs/c002-003-188-189/189.log:5. BOT-189 turn 2: `setup: exit=4`, the brew command printed, `setup-needs-tty: nothing changed`, `fonts after setup: 0`; the declined-answer tests run no command | Met | - |
| AC-008 | REQ-008 | Given the doctor doc, When it is read, Then it reports the font row with its next step | .skilled/commands/doctor/bots.md:73. `rg -n "font" .skilled/commands/doctor/bots.md` prints the row with `brew install --cask font-jetbrains-mono-nerd-font` as its next step | Met | - |
| AC-009 | REQ-009 | Given the window and font scenarios, When an external executor CLI runs them, Then each verdict is PASS and recorded | .skilled/skills/.state/vibe-runs/c002-003-188-189/verdict.md:19, .skilled/skills/.state/vibe-runs/c002-003-188-189/verdict.md:20. `.skilled/skills/.state/vibe-runs/c002-003-188-189/verdict.md`: BOT-188 PASS, BOT-189 PASS on cli-pi `llmgateway/deepseek-v4.1-flash-1017`, model read from the pi session record; recorded in `goal.md` section 4 | Met | - |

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

**Closeable:** Yes

Every row is Met with observed evidence. The on-screen look at the Ghostty window (SC-001, task T010) is a success criterion, not an acceptance row. It is met: the capture `scratch/captures/ui-window-nerd-font.png` shows the font and the icons, checked by the session at the operator's direction.
<!-- /ANCHOR:closure -->
