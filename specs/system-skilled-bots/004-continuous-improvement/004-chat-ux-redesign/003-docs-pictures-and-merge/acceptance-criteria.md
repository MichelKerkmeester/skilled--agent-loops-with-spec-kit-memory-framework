---
title: "Acceptance Criteria: Docs and frames that match the redesigned chat"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "docs pictures and merge acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/003-docs-pictures-and-merge"
    last_updated_at: "2026-12-07T10:57:03Z"
    last_updated_by: "claude-opus"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-docs-pictures-and-merge"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Docs and frames that match the redesigned chat

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 003-docs-pictures-and-merge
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
| AC-001 | REQ-001 | Given the crate at `ee7b61a69a7` holds `COMPOSER_MAX_ROWS` 6, When the style README and the composer scenario are read, Then `rg -n 'COMPOSER_MAX_ROWS. \| 5' .skilled/skills/system-skilled-bots` prints nothing | `rg` printed nothing, exit 1 | Met | - |
| AC-002 | REQ-002 | Given the tab strip and the status bar draw on the page, When the crate README and the components README are read, Then `rg -n -i 'chrome fill'` over both prints no line that puts the strip or the bar on it | Two lines left, each saying no part paints the chrome fill | Met | - |
| AC-003 | REQ-003 | Given the composer is one rounded frame and the chat pane has no top rule, When BOT-094 is read, Then it names neither, and the playbook validator prints `PASS` with `violations=0` | `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=165 categories=19 operator=159 routing_gold_excluded=6 violations=0 warnings=0` | Met | - |
| AC-004 | REQ-004 | Given the crate's code is unchanged, When `design/write-frames.sh` runs in a clean env, Then it exits 0 and prints no `still failing:` line | `EXIT=0`, no `still failing:` line | Met | - |
| AC-005 | REQ-005 | Given the retake ran with `--nerd-font` and the Nerd Font renderer, When both picture indexes are read and sample pictures are looked at, Then each index records JetBrainsMono Nerd Font, the pictures draw the icons, and every linked picture path exists | `font: JetBrainsMono Nerd Font` in both indexes, `27-chat-rows.png` and `04-phone-chat.png` show the robot icon, 198 of 198 picture links resolve | Met | - |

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

Every row is Met with observed evidence.
<!-- /ANCHOR:closure -->
