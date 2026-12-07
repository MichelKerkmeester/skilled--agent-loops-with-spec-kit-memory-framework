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
**Status:** Draft
**Date:** 2026-12-07
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given Ghostty installed and a desktop TTY, When `bots ui` runs, Then the argv starts Ghostty in `JetBrainsMono NF` running `bots ui --terminal here --nerd-font` and the verb exits 0 | The ui-window test | Unmet | - |
| AC-002 | REQ-002 | Given each of the four terminals as the first one found, When the argv is built, Then it matches the flags cited from that terminal's docs | The argv tests and `scratch/terminal-flags.md` | Unmet | - |
| AC-003 | REQ-003 | Given each in-place case, When `bots ui` runs, Then it runs the binary in place as today | The in-place tests | Unmet | - |
| AC-004 | REQ-004 | Given a font folder with and without the font, When `bots setup --check --json` runs, Then the `font` row passes, or warns with the brew command | The setup test and the row on this Mac | Unmet | - |
| AC-005 | REQ-005 | Given the runtime suite, When `npm test` and `npm run typecheck` run, Then both exit 0 | The suite output with its count | Unmet | - |
| AC-006 | REQ-006 | Given `--terminal kitty` with no kitty, When `bots ui` runs, Then it exits 2 and names the terminals found | The flag test | Unmet | - |
| AC-007 | REQ-007 | Given no TTY, When the install step runs, Then it runs nothing and says what it would run | The install step test | Unmet | - |
| AC-008 | REQ-008 | Given the doctor doc, When it is read, Then it reports the font row with its next step | `rg -n "font" .skilled/commands/doctor/bots.md` | Unmet | - |
| AC-009 | REQ-009 | Given the window and font scenarios, When an external executor CLI runs them, Then each verdict is PASS and recorded | The executor run logs and `goal.md` section 4 | Unmet | - |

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

**Closeable:** No

Nothing is built yet. Every row is Unmet.
<!-- /ANCHOR:closure -->
