---
title: "Feature Specification: Claude Code dark theme for the bots terminal screen"
description: "The bots terminal screen still draws one pale-blue accent and a salmon needs-you ink on grey, while the operator chose the Claude dark look in packet 012. This packet sets the dark sheet to Claude Code's dark palette and the light sheet to Claude's warm day palette, then retakes every terminal screenshot."
trigger_phrases:
  - "claude dark theme"
  - "claude code dark theme"
  - "claude day palette"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Claude Code dark theme for the bots terminal screen

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | Complete |
| **Created** | 2026-12-11 |
| **Branch** | `worktrees/671-bots-refinement-research` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots terminal screen draws every role from one style sheet, `runtime/bots-tui/src/style/sheet.rs`. Its dark sheet uses one pale-blue accent (`#afd7ff`) and a salmon needs-you ink (`#d78787`) on grey, so the screen does not show the Claude dark look the operator chose in sibling packet `../012-tui-style-trials/`.

### Purpose
The Dark theme draws Claude Code's dark palette, the Light theme draws Claude's warm day palette, and every terminal screenshot is retaken to show the new look.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ git show HEAD:.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs | grep -n -E 'accent:|needs_you:'
18:        accent: tiers(LIGHT_BLUE, idx(153), hex("#afd7ff")),
23:        needs_you: tiers(YELLOW, idx(174), hex("#d78787")),
70:        mark_needs_you: role(NeedsYou).bold16(),
112:        needs_you: glyph("●", "!"),
235:        accent: tiers(BLUE, idx(25), hex("#1d6fb8")),
237:        needs_you: tiers(YELLOW, idx(131), hex("#af5f5f")),
```
Lines 18 and 23 are the dark accent and needs-you inks. Lines 235 and 237 are the light ones. The command reads the committed file at HEAD, so it shows the state before this change. Every colour value this packet states about the current state quotes this block.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Set the dark sheet's accent, working, needs-you, error, stale, code, keyword and quiet inks, and its fixed fills, to Claude Code's dark palette in `runtime/bots-tui/src/style/sheet.rs`.
- Set the light sheet's inks and panel fills to Claude's warm day palette in the same file.
- Update the colour pins in `runtime/bots-tui/src/style/look.rs`, the pane and PTY tests, and the colour values in `runtime/bots-tui/tests/golden/tiers.txt`.
- Retake the 132 terminal screenshots (116 desktop, 16 mobile), rebuild the contact sheet and set the screenshot index to version 1.4.0.0.
- Update the five docs that named the old colours.

### Out of Scope
- The 16-colour words - that tier draws in the terminal's own palette, so a fixed hex would not apply there.
- A painted page background - the operator chose to keep the terminal background, so the palette sets inks and fixed panel fills only.
- The Mono theme - the operator's decision left it as it was.
- The Orca entry in `THIRD-PARTY-NOTICES.md` - it records what was lifted at a fixed Orca pin. The shapes and words are still used, but the hues and tile colour no longer are, so the entry stays as recorded and is raised in section 10.

### Files to Change

All paths sit under `.skilled/skills/system-skilled-bots/`.

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `runtime/bots-tui/src/style/sheet.rs` | Modify | Dark and light palettes, plus the palette comments |
| `runtime/bots-tui/src/style/look.rs` | Modify | Colour pins in the unit tests |
| `runtime/bots-tui/tests/panes/dl_05.rs`, `dl_07.rs`, `dl_08.rs`, `dl_09.rs`, `dl_10.rs`, `dl_12.rs` | Modify | Pane colour expectations |
| `runtime/bots-tui/tests/panes.rs`, `runtime/bots-tui/tests/pty_smoke.rs` | Modify | Colour expectations in the pane and PTY tests |
| `runtime/bots-tui/tests/golden/tiers.txt` | Modify | Re-recorded colour values only |
| `runtime/bots-tui/README.md`, `runtime/bots-tui/src/style/README.md`, `skilled-bot-status/references/terminal-screen.md`, `USER-GUIDE.md`, `manual-testing-playbook/terminal-screen/themes-and-theme-list.md` | Modify | Docs that named the old colours |
| `assets/screenshots/terminal-screen/desktop/`, `assets/screenshots/terminal-screen/mobile/` | Modify | 132 PNGs retaken: 128 changed, 4 byte-identical |
| `assets/screenshots/terminal-screen/contact-sheet.html`, `assets/screenshots/terminal-screen/index.md` | Modify | Contact sheet rebuilt with 168 images; index header at version 1.4.0.0 |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The dark sheet draws Claude Code's dark values: accent and working `#b1b9f9`, needs-you `#d77757`, error and failed `#ff6b80`, stale `#ffc107`, quiet inks `#999999`, and the tab chip and picked-bot tile `#505050`, each with its 256-colour index. |
| REQ-002 | The light sheet draws Claude's warm day palette: accent `#121212`, quiet and working `#6b6963`, needs-you `#a8502c`, error and failed `#b3261e`, stale `#8a5a17`, and the panel fills `#efeeeb`, `#e7e6e1` and `#dcdad3`. |
| REQ-003 | Every text ink reaches 4.5:1 against its background, every state ink reaches 3.0:1 against each fixed dark fill, and each fixed dark fill lifts at least 1.05:1 off the `#1e1e1e` page. The colour pins in `look.rs` enforce these floors. |
| REQ-004 | The full suite, format check and lint pass: `cargo test --locked --no-fail-fast` prints `1323 passed, 0 failed`, `cargo fmt --check` exits 0, and `cargo clippy --locked --all-targets -- -D warnings` exits 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-005 | All 132 terminal-screen PNGs are retaken (116 desktop, 16 mobile), the contact sheet holds 168 images, and the index header reads version 1.4.0.0. |
| REQ-006 | The five docs that named the old colours no longer contain `#afd7ff`, `#d78787` or `#1d6fb8`. |
| REQ-007 | A visual review of twelve captured frames finds focus, needs-you, failed and quiet ink distinct, and the verdict is recorded in `implementation-summary.md`. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `grep -n 'accent:' runtime/bots-tui/src/style/sheet.rs` prints `hex("#b1b9f9")` on the dark sheet line and `hex("#121212")` on the light sheet line.
- **SC-002**: The Rust suite prints `1323 passed, 0 failed`, and all 132 terminal-screen PNGs are retaken.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Claude Code 2.1.345 binary, the source of the dark values | Med: a later Claude Code release may use other values | Re-check the values against the newer binary before the next palette refresh |
| Dependency | Packet 012 trial record, the basis for the Claude dark choice | Low: the choice would need a new trial | Keep the record in `../012-tui-style-trials/` unchanged |
| Risk | The 256-colour capture tier draws each truecolor value as its nearest table entry | Low: published pictures do not show exact hex | Read the exact values in `sheet.rs` and the pins in `look.rs` |
| Risk | The 16-colour words follow the terminal's own palette | Low: their contrast depends on the terminal, not on this sheet | The 16-colour tier is out of scope and unchanged |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: N/A: the change sets colour values and runs no service, so no latency or throughput target applies.
- **NFR-P02**: N/A: the sheet is a static table of colour values, so no response-time target applies.

### Security
- **NFR-S01**: N/A: the change reads no credential and makes no network call. It edits colour values, tests and docs only.
- **NFR-S02**: N/A: no error message and no stored data change.

### Reliability
- **NFR-R01**: N/A: no uptime target applies to a terminal palette. The Rust suite (1323 passed, 0 failed) is the reliability check.
- **NFR-R02**: N/A: the change adds no failure path. The failure-line frame is one of the twelve reviewed.
<!-- /ANCHOR:nfr -->

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: N/A: the palette is a fixed table, so no input can be empty.
- Maximum input: a 256-colour terminal draws each truecolor value as its nearest table entry. The dark accent `#b1b9f9` draws as index 147, and the needs-you ink `#d77757` as index 173.
- Failure path: a failed turn draws the error ink `#ff6b80` (index 204), which holds at least 3.0:1 on each fixed fill. The failure-line frame is one of the twelve reviewed.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | Six source and test files, five docs, 132 screenshots and a golden tier file |
| Risk | 8/25 | Colour values only, with no auth, API or data change. One shared sheet is read by every screen. |
| Research | 14/20 | The six-style trial in packet 012, the value check against the Claude Code binary, and the twelve-frame review |
| **Total** | **36/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Should the Orca entry in `THIRD-PARTY-NOTICES.md` change now that its hues and tile colour are gone? Open: this packet leaves it as recorded, and the shapes and words it still credits remain in use.
- Which commit carries this change? Open: the change is not committed, and the commit is the operator's step.
<!-- /ANCHOR:questions -->

---
