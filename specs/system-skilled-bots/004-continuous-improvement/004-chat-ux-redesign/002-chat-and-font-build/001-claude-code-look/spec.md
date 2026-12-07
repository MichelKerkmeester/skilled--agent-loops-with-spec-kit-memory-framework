---
title: "Feature Specification: Claude Code look for the bots screen"
description: "The bots screen still draws today's boxed chat in its own inks. This phase builds direction C in Claude Code's colours across all four tabs: open transcript, framed input, status line with the branch, the bot list behind one rule, and Nerd Font icons with today's marks as the fallback."
trigger_phrases:
  - "claude code look"
  - "direction c build"
  - "bots screen claude code palette"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Claude Code look for the bots screen

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 3 |
| **Predecessor** | None |
| **Successor** | 002-stop-and-progress |
| **Handoff Criteria** | The look is in the crate with goldens rewritten, `cargo test --locked` exits 0 and this phase validates strictly |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the chat and font build.

**Scope Boundary**: How the screen looks. The crate's `style/`, `components/`, `screens/` and `layout/`, plus the flag that turns the icon tier on. No change to how a send runs or how the screen starts.

**Dependencies**:
- Direction C and its edge frames in `../../001-references-and-mockups/scratch/mockups/`, drawn by `frames.py`
- Rulings Q186, Q187 and Q188 in `../../decision-record.md`

**Deliverables**:
- The sheet in Claude Code's colour roles, the chat drawn as direction C, the bot list behind one rule, and an icon tier the next phases can turn on
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The bots screen draws its chat inside a box, its input between two quiet rules capped at five rows, and every role in the sheet's own blue, grey and orange inks. The operator picked direction C in Claude Code's colours for the whole app (Q186 to Q188), and none of it is in the crate yet.

### Purpose
The screen draws direction C in Claude Code's colour roles on all four tabs, and still lays out at 80x24, in 16 colours and in ASCII.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from `.skilled/skills/system-skilled-bots/runtime/bots-tui` at `164d7c60536`.
```text
$ grep -n 'COMPOSER_MAX_ROWS' src/style/metrics.rs
102:pub const COMPOSER_MAX_ROWS: usize = 5;
$ grep -n -E '^ +(dim|accent|needs_you|working|tab_fill): tiers' src/style/sheet.rs
13:        dim: tiers(DEFAULT, idx(244), hex("#808080")),
16:        accent: tiers(BLUE, idx(32), hex("#0087d7")),
19:        needs_you: tiers(YELLOW, idx(166), hex("#ea580c")),
20:        working: tiers(YELLOW, idx(136), hex("#be8104")),
38:        tab_fill: tiers(DEFAULT, idx(32), hex("#0087d7")),
211:        dim: tiers(GRAY, idx(248), hex("#a8a8a8")),
213:        accent: tiers(LIGHT_BLUE, idx(110), hex("#84bfeb")),
214:        tab_fill: tiers(DEFAULT, idx(110), hex("#84bfeb")),
226:        dim: tiers(BLACK, idx(241), hex("#636363")),
228:        accent: tiers(BLUE, idx(25), hex("#1d6fb8")),
229:        tab_fill: tiers(DEFAULT, idx(25), hex("#1d6fb8")),
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Set the system and dark sheets to Claude Code's roles: secondary text soft grey (xterm 145), rules, input frame and working line pale blue (153), the selected bot lavender (189), what waits on you salmon (174), reply marks in the terminal's own foreground. The light sheet takes darker inks in the same roles. Mono stays colourless.
- Draw the chat as direction C: no box, your line behind a `▎` accent bar with its sender and time on the row under it, a reply behind a `●` mark with its text indented two cells.
- Draw the input as a rounded frame naming the bot in its top edge, growing to six rows and then scrolling with an `↑ N more lines` mark, and a status line under it: the branch, the message count, the keys from width 90 up, and what waits on you at its right end.
- Draw the bot list with no box, behind one thin rule, on every tab.
- Draw the tab strip and the key row on the page with no band, and only the active tab on a chip.
- Add a Nerd Font icon to the glyphs that have one, drawn only when the screen is told the font is there, with today's mark otherwise.

### Out of Scope
- Stopping a send and the progress text: phase 002 owns them
- Starting the screen in its own window and passing it the icon flag: phase 003 owns that
- The published pictures and docs: the parent's phase 003 owns them

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `bots-tui/src/style/sheet.rs`, `style/look.rs` | Modify | Claude Code roles in the inks, a Nerd Font field on each glyph that has an icon |
| `bots-tui/src/style/metrics.rs` | Modify | `COMPOSER_MAX_ROWS` from 5 to 6 |
| `bots-tui/src/components/turn.rs`, `pane_frame.rs`, `composer.rs`, `scroll_marker.rs`, `sidebar.rs`, `welcome.rs` | Modify | The transcript marks, no chat box, the framed input, the line-counting chip, the bot list rule, the empty chat |
| `bots-tui/src/components/chat_status.rs` | Create | The status line under the input frame |
| `bots-tui/src/screens/chat.rs`, `layout/chat.rs` | Modify | Lay the frame and status line out and give the transcript the rows that are left |
| `bots-tui/src/state/context.rs` | Modify | Read the checkout's branch once a read cycle |
| `bots-tui/src/app.rs`, `main.rs` | Modify | The `--nerd-font` flag |
| `bots-tui/src/components/header.rs`, `tab_bar.rs`, `footer_keys.rs`, `screens/mod.rs` | Modify | The tab strip and the key row on the page itself, with a fill on the active tab alone, as the C frames draw them (amendment approved by the operator after the T012 capture) |
| `bots-tui/tests/golden/`, `tests/gallery/` | Modify | Rewritten frames |
| `manual-testing-playbook/` | Create | One scenario for the look |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The system and dark sheets draw `dim` in xterm 145, `accent` and `working` in 153, the selection in 189 and `needs_you` in 174, with 24-bit values that match, and a sheet test asserts each. The light sheet keeps every role readable on a light page. |
| REQ-002 | The chat pane draws no box. Your message sits behind a `▎` accent bar with sender and time on the row under it, and a reply behind a `●` with its text two cells in. The golden chat frames show it. |
| REQ-003 | The input is a rounded frame in the accent naming the bot in its top edge. A ten-line draft shows six rows and an `↑ 4 more lines` mark, and `COMPOSER_MAX_ROWS` is 6. |
| REQ-004 | A status line under the frame shows the branch, the message count and what waits on you. Below width 90 it drops the keys. Outside a git checkout it drops the branch and draws no error. |
| REQ-005 | Every layout still fits at 80x24, at the 16-colour tier and with `--ascii`, and `cargo test --locked` exits 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | The bot list draws no box on any tab and sits behind one thin rule. |
| REQ-007 | A transcript taller than its window shows a chip such as `↑ 19 lines above · PgUp` that counts lines. |
| REQ-008 | A glyph with an icon draws the Nerd Font icon only under `--nerd-font`. Without it the screen draws today's mark, and `--ascii` still draws the stand-in. |
| REQ-009 | A playbook scenario for the look is written and run on an external executor CLI, with its verdict recorded. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0 with the rewritten goldens, and each new test failed before its change.
- **SC-002**: A capture of the release binary on the stub at 132x30, set beside `C-main-132x30.png`, shows the same rows in the same roles.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `git` on the path for the branch | Med: no branch in the status line | Run it with a short timeout and draw nothing when it fails or is missing |
| Risk | The palette change rewrites every golden and gallery frame, which hides a layout slip among colour diffs | High | Land the palette alone first with its goldens, then the layout in its own commit, so each golden diff carries one kind of change |
| Risk | The light sheet's darker roles read poorly | Low | Check them in the gallery on a light page before the goldens are rewritten |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The branch is read at most once per read cycle, never once per frame.
- **NFR-P02**: A frame draws in no more time than today's, measured with the gallery run before and after.

### Security
- **NFR-S01**: The branch read runs `git` with a fixed argv and no shell, in the checkout the screen was given.
- **NFR-S02**: N/A beyond that: the look reads no new data.

### Reliability
- **NFR-R01**: A git failure, a detached head or a missing `git` never draws an error. The status line drops the branch.
- **NFR-R02**: A terminal without the Nerd Font never shows a missing-glyph box unless `--nerd-font` was passed.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: an empty chat draws the centred bot name, one line saying there are no messages yet and a suggested first question, as `C-empty-132x30.png` does.
- Maximum input: a draft of any length shows six rows and the count of the lines above them.
- Failure path: a failed send stays in the transcript marked in red with its reason, and the draft goes back into the input with `Enter sends it again`.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 18/25 | About 14 files in one crate, most of the change in the sheet and five components |
| Risk | 10/25 | Visible change only, behind goldens, no data or contract changes |
| Research | 6/20 | The mockups and the code map already answer where each part is drawn |
| **Total** | **34/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. Q186 to Q188 settle the look. The light sheet's exact values are picked in the gallery and recorded in the plan.
<!-- /ANCHOR:questions -->

---
