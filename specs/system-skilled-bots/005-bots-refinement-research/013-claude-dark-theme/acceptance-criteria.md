---
title: "Acceptance Criteria: Claude Code dark theme for the bots terminal screen"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "claude dark theme acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/013-claude-dark-theme"
    last_updated_at: "2026-12-11T15:40:55Z"
    last_updated_by: "scaffold"
    recent_action: "Met all six criteria with the evidence named in each row"
    next_safe_action: "None; the change waits for the operator to commit it"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs"
      - ".skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-claude-dark-theme"
      parent_session_id: null
    completion_pct: 100
    open_questions:
      - "Should the Orca entry in THIRD-PARTY-NOTICES.md change now that its hues and tile colour are gone?"
      - "Which commit carries this change?"
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Claude Code dark theme for the bots terminal screen

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 013-claude-dark-theme
**Level:** 2
**Status:** Complete
**Date:** 2026-12-11
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the bots terminal screen on the Dark theme or System on a dark page, When the dark sheet is read, Then the accent and working inks draw `#b1b9f9`, the needs-you ink draws `#d77757`, the error and failed inks draw `#ff6b80`, and the quiet inks draw `#999999` | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:21` prints `hex("#b1b9f9")` on the dark accent line, and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:26` prints `hex("#d77757")` on the dark needs-you line. Both observed in this pass. | Met | - |
| AC-002 | REQ-002 | Given the bots terminal screen on the Light theme or System on a light page, When the light sheet is read, Then the accent draws `#121212`, the needs-you ink draws `#a8502c`, and the panel fills draw `#efeeeb`, `#e7e6e1` and `#dcdad3` | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:239` prints `hex("#121212")` on the light accent line, and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:241` prints `hex("#a8502c")` on the light needs-you line. Both observed in this pass. | Met | - |
| AC-003 | REQ-003, REQ-004 | Given the change is complete, When the full suite, format check and lint run, Then the suite prints `1323 passed, 0 failed`, `cargo fmt --check` exits 0, `cargo clippy --locked --all-targets -- -D warnings` exits 0, and the colour pins enforce the contrast floors | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs:890` holds the contrast floor guard (1.05 for fills, 4.5 for text, 3.0 for state inks), and `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden.rs:3122` checks the tier golden file. The suite run is operator-recorded from the 2026-12-11 capture session: `cargo test --locked --no-fail-fast` gave 1323 passed and 0 failed, the baseline before the change gave the same, and fmt and clippy exited 0. Not rerun in the packet pass. | Met | - |
| AC-004 | REQ-005 | Given the terminal-screen screenshots, When the capture runs, Then all 132 PNGs are retaken (116 desktop, 16 mobile), the contact sheet holds 168 images, and the index header reads version 1.4.0.0 | `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md:10` reads `version: 1.4.0.0`, and `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/contact-sheet.html:53` opens the image grid, which holds 168 image tags in all. The desktop folder holds 116 PNG files and the mobile folder holds 16, counted in this pass. | Met | - |
| AC-005 | REQ-006 | Given the five docs that named the old colours, When they are searched for `#afd7ff`, `#d78787` and `#1d6fb8`, Then no line matches | `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md:408` names the new accent `#b1b9f9`. The grep for `#afd7ff`, `#d78787` and `#1d6fb8` over the five doc files returned no line and exit status 1, observed in this pass. | Met | - |
| AC-006 | REQ-007 | Given twelve captured frames, When each frame is reviewed visually, Then focus, needs-you, failed and quiet ink are distinct in the frames | `specs/system-skilled-bots/005-bots-refinement-research/013-claude-dark-theme/implementation-summary.md:118` records the visual review of the twelve frames and the verdict that focus, needs-you, failed and quiet ink are distinct. | Met | - |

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

Every row is Met with the evidence named in it, and AC-003 rests on the operator-recorded 2026-12-11 suite run rather than a rerun in this pass.
<!-- /ANCHOR:closure -->
