---
title: "Feature Specification: Phase 9: visual-redesign"
description: "Redesigns the look of the bots-ui terminal app in the four areas the operator named, with rendered mockups beside the version 3 before set in `captures/before/` and an approval gate before any build, so the screen reads clean, calm and clear without changing a key."
trigger_phrases:
  - "visual redesign"
  - "phase 20 visual redesign"
  - "bots ui look redesign"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 9: visual-redesign

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-02 |
| **Branch** | `worktrees/639-openbot-020-009-visual-redesign` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 9 of 10 |
| **Predecessor** | 020.010 cut 1 in the crate order of 020 (Q084), which follows 019.003 (PD-15) |
| **Successor** | `002-status-signals`, the next crate unit |
| **Handoff Criteria** | The last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|` with the operator's answer recorded as a Q row, every acceptance row reads `Met`, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots` before 020.002 opens |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 20.9** of the OpenBot parity build: the ninth child of phase 20, built in the crate order after 020.010 cut 1 and before 020.002 (Q077, Q084).

**Scope Boundary**: It writes the design in Phase 1a, the parent amendments after 020.008 merges in Phase 1b, and the build of VR-01 to VR-17 and VR-19 after the approval line reads Met in Phase 3.

**Dependencies**:
- 020.010 cut 1 merged, after 019.003 closed as a whole unit or released by an escape clause of PD-15, so the crate is free (D3, Q084).
- The approval line of `design/visual-spec.md` reading `| **Approved** | Met |`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion (D8).
- 020.008 merged, so Phase 1b can amend the parents and the before shots are in the repository.

**Deliverables**:
- `design/visual-spec.md`, holding the four areas, the palette roles, the glyphs, the frame grammar, the 58 mockups, the phone grids and the approval record.
- `design/mockups/frames.md`, `build.py`, `render_sfmono.py`, the 58 `M01-*` to `M58-*` frames and `compare.html`, holding the rendered mockups beside the before set.
- `research/claude-code-shapes.md`, holding the Claude Code shapes the type and conversation text follow.
- `captures/before/`, the version 3 before set of 87 emulated and 7 window shots, and `scratch/window-font.patch`, the font the window shots are taken in.
- `evidence/review.md`, holding the Fable 5.2 medium review rows of the design and of the build.
- The build rows VR-01 to VR-19, each with its files and, for VR-01 to VR-10 and VR-14 to VR-16, its `vr_NN_` test.
- `captures/after/`, the after set of 87 shots from 020.008's harness, and `captures/after-phone/`, the 14 phone shots.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The operator, looking at the 020.008 before set on 2026-12-02, said the terminal UI "looks pretty bad" and named all four of layout and empty space, header and tab bar, footer and key hints, and colour, borders and framing as the worst parts. Later that day the operator asked for a redesign closer to Orca, and then: "Our app should also work seamlessly when opened as terminal in orca mobile app". On the version 3 review the operator added: "Fonts used, conversation text ui etc should be similar to claude code still feels bit vinecoded". The 28 TX rows of 020 change behaviour, and only 005 touches the look (markdown, `--theme`, code colour). No row targets layout, framing, palette, header, tab bar or footer design.

### Purpose
Redesign the look in those four areas toward Orca and for the Orca mobile app's terminal, and in type and conversation text close to Claude Code, approved by the operator from rendered mockups before any build, so the screen reads clean, calm and clear without changing a key.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `ce58a78e8d9`, from the repository root, with `CR=.skilled/crates/bots-tui`.

```text
$ rg -n 'BLUE|MAGENTA|DARK_GRAY' $CR/src/style/sheet.rs
11:        dim: DARK_GRAY,
17:        scheduled: BLUE,
19:        stopped: DARK_GRAY,
21:        recurring: MAGENTA,
$ rg -n 'CHROME_ROWS' $CR/src/style/metrics.rs $CR/src/state.rs $CR/src/layout/frame.rs
.skilled/crates/bots-tui/src/layout/frame.rs:14:use crate::style::metrics::CHROME_ROWS;
.skilled/crates/bots-tui/src/layout/frame.rs:65:            h.saturating_sub(CHROME_ROWS),
.skilled/crates/bots-tui/src/style/metrics.rs:18:pub const CHROME_ROWS: u16 = 7;
.skilled/crates/bots-tui/src/state.rs:20:    CHROME_ROWS, COMPOSER_FRAMED_ROWS, COMPOSER_MAX_ROWS, DETAIL_BAND, HELP_CELL, MIN_COLS,
.skilled/crates/bots-tui/src/state.rs:869:        usize::from(self.size.rows).saturating_sub(usize::from(CHROME_ROWS))
$ rg -c 'reversed\(\)' $CR/src/style/sheet.rs
2
$ rg -n 'BorderType|fn vr_' $CR/src $CR/tests
(exit 1)
```

Re-pointed after 020.010 cut 1, which moved `src/theme.rs` and `src/view/` into `src/style/`, `src/layout/`, `src/components/` and `src/screens/`: the check that read a moved path reads its new home and was re-run at `c705341a768`.

Quiet states draw in blue, magenta and DarkGray, the chrome takes seven rows, selection and the active tab are reverse video, no card is rounded and no `vr_` test exists. Version 2 reads the same at `5642c84f779` and at the merge `5fef2225ede`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The design: `design/visual-spec.md`, the 58 mockups, the phone grids of the Orca mobile app's terminal and `design/mockups/compare.html` (Phase 1a).
- The parent amendments after 020.008 merges: the 020 parent's phase map, children count, PD-1 crate order, shared-files rows, goal objective and 020.002's Waits for line, the 003 parent's row 20 and BUILD ORCHESTRATION waits, and Q075 to Q078 in the 003 decision record (Phase 1b).
- The build of VR-01 to VR-17 and VR-19 after the approval line reads Met (Phase 3).

### Out of Scope
- Any key change. `src/keys.rs` is not edited, because a key change belongs to 020.001's key map. The key changes a phone needs are named for 020.001 in visual-spec.md section 11.3. Two operator amendments follow. Q091 moves only the test expectations of `src/keys.rs` that follow the body height change, so the page size changes and no binding, footer label or key behaviour does. Q082 is the approve guard the operator folded into VR-10, which changes what `y` does in `src/state.rs` and edits no binding.
- Any new dependency in `Cargo.toml` (PD-3).
- Any behaviour or data change other than VR-10's approve guard (Q082). The redesign changes how the screen draws, not what it does.
- Fewer footer labels, because that is a key-map amendment (visual-spec.md section 17).
- Mouse mode, unless the operator approves it (visual-spec.md section 11.4).
- The mascot of M29 (VR-18), which the operator declined on 2026-12-02.
- Any row of 020.002 to 020.007.
- Any Anthropic branding, logo or wording.

### Build rows

Every row lands in Phase 3 only, after the approval line reads Met. Each row of VR-01 to VR-10 and VR-14 to VR-16 has a test named `vr_NN_<what>` so `ct vr_NN_` finds it. VR-11 is a sweep, VR-12 docs, VR-13 and VR-17 shots. VR-18 is declined and VR-19 is a file row with no `vr_` test. Paths are relative to `.skilled/crates/bots-tui/`. Each commit also updates exactly the crate frame documents with their packet copies (PD-11), snapshots and tests its change breaks, which the Breaks column lists, so the crate suite is green after each commit. The eighteen rows land in this order: VR-01, then VR-02 to VR-04 as one wave in one commit, VR-05, VR-06, VR-07, VR-14, VR-08, VR-09, VR-10, VR-15, VR-16, VR-11, VR-12, VR-13, VR-17 and VR-19. VR-18 is not built. VR-02 to VR-04 share one commit because VR-02 has no drawable state without the other two, and the wave ends green. The Breaks lists come from reading the tests at `5642c84f779`, and the merge `5fef2225ede` adds one test to them, `fs_09_the_first_run_page_names_bots_setup` in `tests/panes/first_run.rs`, which VR-08 lists. A test outside its row's list that turns red stops the row until the list in `spec.md` names it. 020.008's harness takes the after shots once, at VR-13 (all 87 desktop shots) and VR-17 (the 14 phone shots), which covers every row's After column.

| Row | Change | Files | Test | Breaks, updated in the same commit | After shots |
|-----|--------|-------|------|------------------------------------|-------------|
| VR-01 | Palette roles, tier rule, status shapes, tile and glyphs of visual-spec.md sections 3 and 4 as values, muted as 244 and `#808080` where the tier holds it, with an ASCII stand-in for every new glyph, and the band pair of the operator's turn in Chat. Lifts two Orca hue values and a darkened third, shapes and the tile colour, so it writes the Orca section (MIT, Copyright (c) 2026 Lovecast Inc., the pin and the lifted paths of visual-spec.md section 16). The gallery's every_key_reaches_a_cell refuses a sheet key no component draws, so VR-01 writes the values of the keys that exist and the changed glyphs, and each new key lands with the row that first draws it: the tile with VR-07, the band pair and `•` with VR-09, `━` and `┯` with VR-03, `⎿` with VR-08 and `▌` and `┬` with VR-14, each with its ASCII stand-in | `src/style/sheet.rs`, `src/style/look.rs`, `src/style/mod.rs`, `src/style/ascii.rs`, `src/lib.rs`, `src/main.rs`, `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` (from the repository root) | `vr_01_theme_roles_hold_the_designed_values` in `src/style/look.rs`, and `vr_01_tier_follows_colorterm_then_term` in `src/lib.rs` for the tier rule, on the returned values, styles and tiers only | `src/style/` unit tests, the unit tests of `src/screens/mod.rs`, `src/components/banner.rs` and `src/components/status_mark.rs`, `tests/panes/activity.rs`, `tests/panes/routines.rs`, `tests/panes/reorder.rs`, `tests/panes/budget.rs`, `tests/panes/support.rs`, `tests/panes.rs`, `tests/panes/inbox.rs`, `tests/panes/markers.rs`, `tests/panes/snapshot.rs`, `tests/chat/flow.rs`, `tests/end_to_end.rs`, `tests/pty_smoke.rs` (its composer prompt), the `Options` literals of `tests/panes/clip.rs` and `tests/panes/states.rs`, the golden in `tests/golden/`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` (the mark `›` becomes `❯`) | 05, 83 |
| VR-02 | Five chrome rows of section 5 and `body_rows` as `rows - 5` | `src/style/metrics.rs`, `src/layout/frame.rs`, `src/state.rs`, `src/screens/mod.rs`, `src/components/banner.rs` | `vr_02_bands_give_the_body_every_row_the_chrome_leaves` in `tests/panes.rs`: body `(0,2,80,19)` at 80x24, `(0,2,140,35)` at 140x40, `(0,2,46,31)` at 46x36 and `(0,2,24,3)` at 24x8 | One wave with VR-03 and VR-04: the unit tests of `src/layout/frame.rs`, `src/screens/mod.rs`, `src/components/overlay_panel.rs`, `src/components/banner.rs`, `src/components/status_line.rs`, `src/components/footer_keys.rs` and `src/state.rs`, the test module of `src/keys.rs` for the page size (Q091), `tests/gallery.rs`, `tests/gallery/frame.rs`, the golden in `tests/golden/`, `tests/panes/inbox.rs`, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/clip.rs`, `tests/panes/chat.rs`, `tests/panes/markers.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/refusal.rs`, `tests/answer_flow/support.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 75, 77 |
| VR-03 | Top bar and tab underline of section 7, with its narrow fitting order, the empty right side beside a sidebar and ┯ where the underline crosses the sidebar divider. Lifts the foreground tab line. It adds the `━` glyph key and the `tab_underline` role, and removes the bracket glyphs. `┯` lands with VR-14, the first row that draws the sidebar divider. | `src/components/header.rs`, `src/components/tab_bar.rs`, `src/components/rule.rs`, `src/screens/mod.rs`, `src/style/sheet.rs`, `src/style/look.rs` | `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `tests/panes.rs`, at 140, 100, 46 and 24 columns and with Mono | The wave list of VR-02, and the unit tests of `src/components/header.rs`, `src/components/tab_bar.rs` and `src/components/rule.rs` | 17, 18, 19, 20, 21, 77 to 80 |
| VR-04 | Status row priority, the notice `● N need you` with its words as text, not bold (VR-14 hides it beside the sidebar), the working text that gives way to `Activity read <age>` once the read is 30 s old and the footer's left margin of section 8. Lifts the words of the needs-you line | `src/components/status_line.rs`, `src/components/footer_keys.rs`, `src/components/banner.rs`, `src/screens/mod.rs` | `vr_04_status_row_holds_the_notice_beside_the_working_count` and `vr_04_status_row_gives_the_age_of_an_old_activity_read` in `tests/panes.rs`: a working row in a read 31 s old draws `Activity read 31s ago` and no working count, a read 29 s old draws the count, a fresh read with nothing working draws `Activity read 0s ago`, no read draws neither | The wave list of VR-02, and the unit tests of `src/components/status_line.rs`, `src/components/footer_keys.rs` and `src/components/banner.rs`, and `tests/pty_smoke.rs` (it waits for `pending approval`) | 22, 61 to 65 |
| VR-05 | Footer lines of section 8: both lines muted whole, labels unchanged | `src/style/sheet.rs` (the `footer` role), no text moves in `src/components/footer_keys.rs` | `vr_05_footer_keeps_every_label_in_one_muted_weight` in `tests/render_keys.rs`: the typing line whole at 80x24 and no cell of either line outside the muted style | The golden in `tests/golden/`. The frame documents compare text and no text moves | 66 to 73 |
| VR-06 | List panes of section 10: captions in counts without the tab's name, muted group headings, ages at the row's end, the second line of a needs-you row, the three Inbox groups with no tile, selection by bold `❯`, as many blank rows between groups as fit, from the top, with one left under the list and no heading last without a row. Lifts the row and heading anatomy | `src/style/sheet.rs`, `src/style/look.rs`, `src/style/README.md`, `src/layout/pane.rs`, `src/components/activity_row.rs`, `inbox_row.rs`, `routine_row.rs`, `group_heading.rs`, `pane_frame.rs`, `empty_state.rs`, `loading.rs`, `error_body.rs` and `first_run.rs` (the list margin), `src/screens/activity.rs`, `inbox.rs`, `routines.rs` and `chat.rs` (the chat pane keeps no margin) | `vr_06_selected_row_reads_by_its_mark_not_reverse_video` in `tests/panes.rs`, which also asserts the muted heading, the right-aligned age and that only the selected name is bold | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/gallery.rs`, `tests/gallery/frame.rs`, `tests/gallery/lists.rs`, `tests/panes/states.rs`, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/budget.rs`, `tests/panes/clip.rs`, `tests/panes/filter.rs`, `tests/panes/inbox.rs`, `tests/panes/markers.rs`, `tests/panes/reorder.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` | 05, 10, 15, 74, 81 |
| VR-07 | The detail text as the bot page of sections 6 and 10, with no border: tile, name and now line on one line, the ask, the facts as one muted block with times relative first and then a short local date, no id, no file path and no empty or zero value, on Routines no line the selected row already shows, Activity and Upcoming rows each under its heading, beside the list from 100 columns on the three list tabs and never on Chat. Lifts the section order and its words. It adds the tile ink and role to the sheet. | `src/state.rs` (the offset function), `src/lib.rs` and `src/app.rs` (the binary's zone), `src/text/age.rs` (times), `src/components/detail_block.rs`, `routine_row.rs` (the next fire's date), `pane_frame.rs`, `empty_state.rs`, `loading.rs`, `error_body.rs` and `first_run.rs` (the pane kind), `src/layout/pane.rs` and `src/style/metrics.rs` (the split from 100 columns), `src/style/sheet.rs`, `src/style/look.rs` and `src/style/README.md` (the tile, and the spent label width), `src/screens/activity.rs`, `inbox.rs`, `routines.rs` and `chat.rs` | `vr_07_detail_is_text_with_no_border`, `vr_07_detail_sits_beside_the_list_from_100_columns` and `vr_07_times_read_as_an_age_and_a_local_date` in `tests/panes.rs`, the second at 99, 100 and 120 columns, and the third at offset zero and at plus 60 minutes, for today, another day, a passed next fire and a missing value. The third also draws `last 3 runs failed`, `due 1d ago`, `expired 6d ago` and a date of another year with its year. `State` holds the function that gives the local offset of an instant, UTC in the tests and `libc::localtime_r` in the binary | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/gallery.rs` (each key is now looked for at all three tiers, so the tile reaches a cell), `tests/gallery/frame.rs`, `tests/gallery/lists.rs`, `tests/end_to_end.rs` (its state takes the UTC zone), `tests/panes/markers.rs`, `tests/panes.rs`, `tests/panes/activity.rs`, `tests/panes/inbox.rs`, `tests/panes/routines.rs`, `tests/panes/sanitize.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 05, 10, 15, 27, 59, 60 |
| VR-08 | Empty, loading, error, stale and filter bodies with the title where the first row would stand and no centring, the bots list under an empty Activity below sidebar width in the sidebar's two-line form while every bot fits and first run as plain lines from the top left. Lifts the empty list's words and the list of what each tab holds. It adds the `⎿` glyph key. | `src/components/empty_state.rs`, `loading.rs`, `error_body.rs`, `first_run.rs` and `sidebar.rs` (the bots list without tiles when it overflows), `src/screens/mod.rs`, `activity.rs`, `inbox.rs` and `routines.rs` (the stale caption), `src/style/sheet.rs`, `src/style/look.rs` and `src/style/ascii.rs` (the `⎿` key) | `vr_08_empty_panes_start_where_the_first_row_would` and `vr_08_first_run_names_the_next_command` in `tests/panes.rs`, the second also at 140x40 with the tab lines and at 80x16 without them, and it keeps the line `bots setup sets up this repository and its first bot.` | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/gallery.rs`, `tests/panes.rs`, `tests/panes/filter.rs`, `tests/panes/first_run.rs`, `tests/panes/routines.rs`, `tests/panes/states.rs`, `tests/panes/support.rs`, `tests/panes/wide.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 01 to 04, 06 to 09, 11 to 14, 16, 58 |
| VR-09 | Chat as one column at every width (section 10): the operator's turn as a band behind its text, the reply as text after `•` with one muted line after it, the operator's facts as one muted line under the band with an age only and no clock time or date, the caption without the conversation's file path, no run id, one blank line between turns, the working line, the folded ask, the transcript from the top of its pane on a desktop and the composer as two muted rules with the bot's name in the top one and a mark that turns bold while typing, the composer one bare row under 8 body rows, the folded ask from 28 body rows and only where the status row does not hold the notice, that is beside the sidebar. Lifts the folded ask. It adds the band pair inks and roles and the `•` glyph key. | `src/components/turn.rs`, `composer.rs`, `working_line.rs`, `pane_title.rs` (the caption) and `pane_frame.rs`, `src/screens/chat.rs`, `src/state.rs` (the transcript lines, the chat width and window), `src/layout/pane.rs` (one column), `src/style/metrics.rs` (the composer's eight rows), `src/style/sheet.rs` and `src/style/look.rs` | `vr_09_operator_turn_is_a_band_behind_its_text` (truecolor, indexed, and no band with Mono), `vr_09_reply_metadata_is_one_muted_line_after_the_text` (an age and no clock time or date, `now` on a turn of today), `vr_09_composer_mark_turns_bold_while_typing`, `vr_09_composer_is_one_bare_row_under_eight_body_rows` at 7 and 8 body rows and `vr_09_folded_ask_draws_from_28_body_rows` (beside the sidebar at 140x40, and not at 46x36, where the status notice says it), and `vr_09_transcript_starts_at_the_top_on_a_desktop` in `tests/chat.rs`, the last at 140x40 from the top, at 80x24 and 46x36 at the bottom, and with a transcript taller than the pane at its newest row | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/gallery.rs`, `tests/gallery/chat.rs` and `tests/gallery/frame.rs`, `tests/panes.rs`, `tests/panes/chat.rs`, `tests/chat.rs`, `tests/chat/flow.rs`, `tests/chat/support.rs`, `tests/pty_smoke.rs`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 23 to 39, 64, 72, 80, 86 |
| VR-10 | Docked panels of sections 6, 9 and 10 under one bold rule with no box: approval and question, command menu and help, the body behind at its own weight without its `❯`, the status line only when it says more than ready, the title dropped first when the panel does not fit, with its facts after the question, and no rule or blank row under 6 body rows, and the grant's expiry as a local time, the grant's facts in the five phrases of section 10 and a panel that still does not fit paging with the existing `↓N`. It also builds the approve guard of OX-06, folded in by the operator (Q082, DV-42): `y` approves only when the approval panel shows the ask, the last line of the question in view, and before that it sends nothing and the status line reads `read the ask first`. `src/keys.rs` is not edited, except the test expectations that follow the body height change (Q091). Lifts the order of the ask | `src/components/overlay_panel.rs`, `palette_panel.rs`, `palette_confirm.rs`, `help_panel.rs` and `panel.rs`, `src/layout/overlay.rs` (the dock and the guard's measure), `src/layout/palette.rs`, `src/screens/mod.rs`, `activity.rs`, `inbox.rs` and `routines.rs` (no focus mark behind a panel), `src/state.rs` (the guard and the local expiry), `src/style/sheet.rs` and `src/style/look.rs` (the panel rule) | `vr_10_panels_dock_to_the_bottom_and_fit_their_content` and `vr_10_ascii_draws_a_stand_in_for_every_new_glyph` in `tests/panes.rs`, and `vr_10_approve_waits_until_the_ask_is_shown` in `tests/answer_flow.rs`, which fails on today's `ApproveOnce` arm (`src/state.rs:3004`): at 24x8 with the last line of the question out of view `y` sends no answer and the status line reads `read the ask first`, and once that line is in view `y` sends `approve`. The first also draws the `Re-run:` line in the panel and in the status row, a facts line that breaks at the width and each of the five grant phrases | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/gallery.rs`, `tests/panes.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/refusal.rs`, `tests/answer_flow/support.rs`, `tests/render_keys.rs`, `tests/end_to_end.rs`, `tests/pty_smoke.rs`, `tests/panes/support.rs`, `tests/chat.rs`, `design/mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `design/chat-mockups.md` with its packet copy `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | 40 to 47, 52 to 57, 69, 70, 73, 87 |
| VR-11 | Final sweep: confirm every frame document and packet copy pair is identical and run the whole crate gate once more. No copy work, because each row updates its packet copies in its own commit (PD-11) | None, a check only | The diff CI runs, `diff specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md .skilled/crates/bots-tui/design/mockups.md` and `diff specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md .skilled/crates/bots-tui/design/chat-mockups.md` from the repository root, prints nothing, and the full crate gate passes | None | None |
| VR-12 | Docs: the glyph table, the colour roles and tiers, the `NO_COLOR` line, the five bands, the sidebar, the phone grids, the top bar and the status row | `README.md`, `src/README.md`, `src/components/README.md`, `src/screens/README.md`, `src/layout/README.md`, `src/style/README.md`, `tests/README.md`, `tests/panes/README.md`, `tests/chat/README.md`, `tests/answer_flow/README.md`, `design/README.md`, and from the repository root `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | `rg -c '❯' README.md` and `rg -c '━' README.md` each print at least `1`, and `rg -n 'row above the status row\|bracketed and reversed\|h-4' src/components/README.md src/screens/README.md` prints nothing | None | None |
| VR-13 | The after set: 020.008's harness takes all 87 shots into `F/captures/after/`, and `compare.html` gains the after shot | `F/captures/after/`, `F/scratch/capture/` (this unit's copy of the harness, with `shots-after.tsv`), `F/design/mockups/build.py`, `F/design/mockups/compare.html` and `F/design/mockups/after/` | `ls F/captures/after/emulated/*.png \| wc -l` prints `87` | None | All |
| VR-14 | Bots sidebar of section 6 from 132 columns: header, two lines per bot, the six line rules, `▌`, the one-line overflow and `N more`, no sidebar without a bot, the main pane geometry and the status notice hidden wherever the sidebar is drawn. `model.rs` parses `dispatchedAt`, `exitReason` and `exitClass` of the status row's `lastRun`, a field the status payload already holds. Lifts the sidebar row. It adds the `▌`, `┬` and `┯` glyph keys. | `src/components/sidebar.rs` (new) and `src/components/mod.rs`, `src/model.rs`, `src/state.rs` (`sidebar` and the chat width), `src/layout/frame.rs` (the body split), `src/layout/pane.rs` (the list kinds beside the sidebar), `src/layout/overlay.rs` (a panel measured in the main pane), `src/components/rule.rs`, `src/components/status_line.rs`, `src/screens/mod.rs`, `activity.rs`, `inbox.rs` and `routines.rs`, `src/style/sheet.rs`, `src/style/look.rs` and `src/style/metrics.rs` | `vr_14_sidebar_draws_from_132_columns_and_takes_no_key`, `vr_14_sidebar_line_follows_the_first_rule_that_applies` and `vr_14_sidebar_never_claims_work_from_an_old_read` in `tests/panes/wide.rs`. The second draws `Run failed` with its age for each class `author`, `environment`, `hub` and `budget` and for `operator` with a reason other than `awaiting-decision`, and `Run ended` with its age for `operator` with `awaiting-decision` and no open item and for no class. The third draws Inbox, Routines and Chat with a working row in an Activity read 31 s old and in no read at all: no line holds `◑` or `Working`, and the bot's line gives its last run in the past with its age. At 29 s it draws `◑ Working` | The unit tests of the files it changes, `tests/gallery.rs` and `tests/gallery/frame.rs` (the sidebar's gallery row and a 140x40 frame), `vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` in `tests/panes.rs` (its 140x40 rule gains the tee), and `src/components/README.md` names the new file in VR-12. No test or frame document draws 132 columns or more at `5642c84f779` | 05, 10, 15, 27, 40, 41, 59, 75 |
| VR-15 | Phone grids of section 11.2: the four docked detail lines under one rule from 28 body rows under 100 columns, the composer in one bare row and the approval without its title at 92x12, and the frame at 46x36, 92x12 and the 16 rows left above the keyboard | `src/layout/pane.rs` (the dock rows), `src/components/pane_frame.rs`, `src/components/detail_block.rs` (the four-line form), `src/screens/activity.rs`, `inbox.rs` and `routines.rs`, `src/style/metrics.rs` | `vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows`, `vr_15_landscape_draws_every_screen_without_a_cut_key` and `vr_15_a_turn_redraws_the_whole_frame` in `tests/panes/wide.rs`: Activity, Inbox, Routines, Chat, an approval and an empty state at 46x36 and 92x12, each with its bottom 16 rows checked for the selected item, the replies and the composer | The unit tests of the files it changes, the golden in `tests/golden/`, `tests/panes/wide.rs`, `activity_blank_rows_follow_the_blocks_that_fit` in `tests/panes/activity.rs` (the 46x36 body now keeps six rows for the dock) | None, VR-17 takes them |
| VR-16 | The phone key rail reaches every needed action of section 11.3: the exact byte sequences the Orca app sends, through a pseudo-terminal at 46x36 | None, a test only | `vr_16_phone_rail_bytes_reach_every_action` in `tests/pty_smoke.rs`: `ESC 1` to `ESC 4`, `[` and `]`, `ESC [ A` and `ESC [ B`, `CR`, `ESC`, `7f`, `ESC [5~` and `ESC [6~`, `03`, `0c` (Ctrl+L, the redraw), `15`, typed text as backspaces plus text and a bracketed paste | `tests/pty_smoke.rs` | None |
| VR-17 | The after set at the phone grids: 020.008's harness takes Activity, Inbox, Routines, Chat, an approval, the composer while typing and an empty state at 46x36 and at 92x12 | `F/captures/after-phone/`, and in this unit's harness copy `F/scratch/capture/capture.sh` (the `after-phone` set) with `shots-after-phone.tsv` | `ls F/captures/after-phone/*.png \| wc -l` prints `14` | None | All of its own |
| VR-18 | DECLINED by the operator on 2026-12-02 and not built: one mascot beside the first-run card. The number stays so no other row moves | None | None | None | None |
| VR-19 | The current app's screenshots live in the skill folder: `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` holds real app captures only (`desktop/` PNGs at desktop grids, a real-window shot with a `window-` filename prefix, `mobile/` PNGs at the phone grids, `index.md`, `contact-sheet.html`), its `index.md` states head, binary version and font. VR-17's 14 phone shots go to `mobile/`. The set is replaced by the after set of VR-13, and by any later after set of 020.008's harness, in the change that takes it. The set of today is placed in Phase 1a, and the row closes with the after set. `desktop/` holds no `window-` shot until 020.008's after set retakes the window shots, because the old window shots showed the old look and the after set took none (`window: skipped` in `index.md`). The epic's Q107 ungrouped the former `emulated` subfolder into `desktop/` itself. The folder is under `assets`, because the skill checker allows `assets` and not a root `screenshots` folder | `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` and the one link to it in `.skilled/skills/system-skilled-bots/README.md` | `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/*.png \| wc -l` prints `87`, `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/mobile/*.png \| wc -l` prints `14` and `rg -c '^(Head\|bots-ui\|font): ' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `3` | None | All |

### Decisions

| D | Decision |
|---|---|
| D1 | The redesign covers the four areas the operator named (Q076), the operator's request to move the look toward Orca, the operator's request that the app works in the Orca mobile app's terminal and the operator's version 3 request that type and conversation text read like Claude Code, and nothing else, as `design/visual-spec.md` states them |
| D2 | No key change: `src/keys.rs` is not edited, and every footer label keeps its text, line and priority. Key changes a phone needs are named for 020.001 in visual-spec.md section 11.3. Two operator amendments. Q091 moves only the test expectations of `src/keys.rs` that follow the body height change, so the page size changes and no binding, footer label or key behaviour does. Q082 is VR-10's approve guard, which changes what `y` does in `src/state.rs`, edits no binding, and 020.001 reads it as already made |
| D3 | Crate order: after 020.010 cut 1 has merged and before 020.002 (Q077, amended by Q084). The 020 parent's PD-1 states the whole order: 019.003, then 020.010 cut 1, then 020.009, then 020.002 to 020.007, then 020.010 cut 2. The VR rows read their files through the re-anchor table of `010-ui-architecture/design/ui-architecture.md` section 14.1 |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin |
| D5 | One Fable 5.2 medium review of each design version that goes to the operator before the approval handoff, one of the build diff before merge and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported |
| D6 | Each build row VR-01 to VR-10 has a test named `vr_NN_`, in `src/theme.rs` for VR-01 and in the crate's `tests/` for the rest. VR-14 to VR-16 have tests too, VR-11 is a final sweep, VR-18 is declined and not built and VR-19 is a file row with no `vr_` test. Each row updates in its own commit exactly the crate frame documents with their packet copies (PD-11), snapshots and tests its change breaks, VR-02 to VR-04 land as one wave in one commit, and the crate suite is green through `suite-lock.sh` after each commit. VR-11 does no copy work. No new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios |
| D7 | No change lets a bot start, queue, schedule or answer another bot. No Anthropic branding, logo or wording. The Claude Code shapes of `research/claude-code-shapes.md` are screen shapes only |
| D8 | Phase 3 opens only when the last line of `design/visual-spec.md` reads `\| **Approved** \| Met \|`, which only the coordinator sets after the operator approves the mockups through AskUserQuestion |
| D9 | A bots sidebar draws from 132 columns, takes no focus and no key and needs no read the app does not make, so outside Activity its line is a last result worded in the past with its age (visual-spec.md section 6, DV-08) |
| D10 | Each row that lifts a part of Orca names its path (visual-spec.md section 16), and VR-01 writes the Orca section of THIRD_PARTY_NOTICES.md before any other lifting row. The Orca name, its logo, third-party icons and fonts and every bot-to-bot or run-from-screen surface stay out |
| D11 | Mouse mode stays out unless the operator approves it (visual-spec.md section 11.4), and the mascot of M29 is declined (operator, 2026-12-02) |

Q075 to Q078 and Q082 to Q085 are in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, written in Phase 1b (T009). AC-022 checks that they exist.

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `F/design/visual-spec.md` | Create | 1a | The design, ending with the approval record |
| `F/design/mockups/frames.md`, `build.py`, `render_sfmono.py`, `M01-*` to `M58-*` (`.ans`, `.txt`, `.png`), `before/*.png` and `compare.html` | Create | 1a | The mockups and the before and after page |
| `F/research/claude-code-shapes.md` | Create | 1a | The Claude Code shapes the type and conversation text follow, each with where it was seen |
| `F/captures/before/` | Create | 1a | The version 3 before set: 87 emulated shots and 7 window shots, with `index.md` and `contact-sheet.html` |
| `F/scratch/window-font.patch` | Create | 1a | The `window.sh` patch that takes the window shots in SF Mono Medium 15, so they match the mockups |
| `F/evidence/review.md` | Create | 1a, 3 | The Fable 5.2 medium review rows |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md` and `goal.md`, the sibling `spec.md` and `tasks.md` files that state the count of children, `001-key-map-delta/spec.md`, `002-status-signals/spec.md` and the `008-screen-captures/` docs | Modify | 1b | Phase map rows 9 and 10, ten children, PD-1 order, the PD-5 and PD-6 notes, the golden line, shared-files rows, objective, 020.001's notes, 002's wait and 008's skill-folder copy |
| `specs/system-skilled-bots/003-openbot-parity-build/spec.md` and `decision-record.md` | Modify | 1b | Row 20, the waits rows, Q075 to Q078 and Q082 to Q085 |
| `.skilled/crates/bots-tui/src/theme.rs`, `src/lib.rs`, `src/main.rs`, `src/model.rs`, `src/state.rs`, `src/view/mod.rs`, `view/header.rs`, `view/tabs.rs`, `view/banner.rs`, `view/footer.rs`, `view/panes.rs`, `view/overlay.rs` and `view/sidebar.rs` (new) | Modify, Create | 3 | VR-01 to VR-17, with `view/sidebar.rs` new |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | 3 | VR-01, the Orca section |
| `.skilled/crates/bots-tui/tests/panes.rs`, `tests/panes/activity.rs`, `budget.rs`, `chat.rs`, `clip.rs`, `filter.rs`, `first_run.rs`, `inbox.rs`, `markers.rs`, `reorder.rs`, `routines.rs`, `sanitize.rs`, `states.rs`, `support.rs` and `wide.rs`, `tests/chat.rs`, `tests/chat/flow.rs` and `support.rs`, `tests/render_keys.rs`, `tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `refusal.rs` and `support.rs`, `tests/end_to_end.rs`, `tests/cli_client.rs` and `tests/pty_smoke.rs` | Modify | 3 | The `vr_NN_` tests and the tests the new look breaks, per row in the Breaks column of the build rows |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` | Modify | 3 | The rows whose Breaks column names them |
| The two packet copies of those documents, `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modify | 3 | The same rows, in the same commit as the document (PD-11) |
| `.skilled/crates/bots-tui/README.md`, `src/README.md`, `src/view/README.md`, `tests/README.md`, `tests/panes/README.md`, `tests/chat/README.md`, `tests/answer_flow/README.md`, `design/README.md` and `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | 3 | VR-12 |
| `F/captures/after/` | Create | 3 | VR-13, the after set from 020.008's harness |
| `F/captures/after-phone/` | Create | 3 | VR-17, the phone after set at 46x36 and 92x12 |
| `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/` and the one link to it in `.skilled/skills/system-skilled-bots/README.md` | Create, Modify | 1a, 3 | VR-19: the current app's captures, placed in Phase 1a and replaced by the after set of VR-13 in `desktop/` in Phase 3, with VR-17's phone shots in `mobile/` |
| `F/review/` and `F/review-archive/` | Create | 1a | The 10-iteration deep review of version 3 by two lineages, its merged registry and `review/review-report.md` |
| `F/design/operator-pairs.md` | Create | 1a | Before and after pairs for the operator, with absolute PNG paths |
| This folder's `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Modify | All | This child's docs |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance check |
|----|-------------|------------------|
| REQ-001 | `design/visual-spec.md` covers the four areas, each with a Current, a Target and a Change section | `rg -c '^## [6-9]\. (LAYOUT AND EMPTY SPACE\|HEADER AND TAB BAR\|FOOTER AND KEY HINTS\|COLOUR, BORDERS AND FRAMING)$' $F/design/visual-spec.md` prints `4` and `rg -c '^### (Current\|Target\|Change)$' $F/design/visual-spec.md` prints `12` |
| REQ-002 | Colours are named roles mapped to 16-colour, 256-colour and truecolor values | `rg -c '^[\|] (text\|muted\|accent\|attention\|working\|done\|error) [\|]' $F/design/visual-spec.md` prints `7` |
| REQ-003 | The 58 mockups exist as ANSI files and are rendered to PNG with this unit's `render_sfmono.py` in SF Mono Medium 15 at line height 1 | `ls $F/design/mockups/M*.ans \| wc -l` and `ls $F/design/mockups/M*.png \| wc -l` each print `58`, and `/usr/bin/python3 $F/design/mockups/build.py --check` prints `checked=58 stale=0`: it rebuilds every `.ans` and `.txt` from `frames.md` in memory, compares each with the file and checks that each PNG measures its columns times 18 by its rows times 36 pixels, the cell `render_sfmono.py` draws in SF Mono Medium 15 |
| REQ-004 | `compare.html` puts the app today on the left, the target in the middle and on the right the matching Orca screen in words with its source path and the Claude Code shape in words. No screenshot of either is embedded | `rg -c 'class="pair( declined\| weighed)?"' $F/design/mockups/compare.html` prints `58`, and `rg -o 'src="[^"]+"' $F/design/mockups/compare.html \| sed 's/^src="//;s/"$//' \| while read p; do test -f "$F/design/mockups/$p" \|\| echo "missing $p"; done` prints nothing |
| REQ-005 | `spec.md` lists the build rows VR-01 to VR-19, each naming its files and, for VR-01 to VR-10 and VR-14 to VR-16, a test. VR-18 names itself declined and VR-19 is a file row with no `vr_` test | `rg -c '^[\|] VR-[0-9]{2} [\|]' $F/spec.md` prints `19`, `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do rg -q "^[\|] VR-$n [\|].*vr_${n}_" $F/spec.md \|\| echo "no test in VR-$n"; done` prints nothing, `rg -c '^[\|] VR-18 [\|] DECLINED' $F/spec.md` prints `1` and `rg -c '^[\|] VR-19 [\|].*vr_19_' $F/spec.md` prints nothing |
| REQ-006 | The design waits for the operator: the last line of `design/visual-spec.md` reads `\| **Approved** \| Pending \|` until the coordinator sets `Met` after the operator approves through AskUserQuestion, with the answer as a Q row whose id stands in the `\| **Answer** \|` row above that line | `Q=$(sed -n 's/^[\|] [*][*]Answer[*][*] [\|] \(Q[0-9]*\) [\|]$/\1/p' $F/design/visual-spec.md); test -n "$Q" && rg -q "^### $Q$" $P/decision-record.md && tail -n 1 $F/design/visual-spec.md` prints `\| **Approved** \| Met \|`, so it fails while the answer row reads `Pending` or names a Q row the decision record lacks |
| REQ-007 | A Fable 5.2 medium review of each design version that goes to the operator and one of the build record a pass and no open fail. The build review's row starts `\| build: ` and the rows of the version 2 and version 3 design reviews start `\| v2 design: ` and `\| v3 design: `, so each counts apart from the version 1 rows | `rg -c '[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `2`, `rg -c '^[\|] v2 design: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1`, `rg -c '^[\|] v3 design: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1`, `rg -c '^[\|] build: .*[\|] fable [\|] medium [\|] pass [\|]$' $F/evidence/review.md` prints at least `1` and `rg -c '[\|] fail [\|]$' $F/evidence/review.md` prints nothing |
| REQ-008 | Every build row VR-01 to VR-10 and VR-14 to VR-16 has its passing `vr_NN_` test, VR-10's approve guard included | `for n in 01 02 03 04 05 06 07 08 09 10 14 15 16; do ct vr_${n}_ >/dev/null \|\| echo "no test vr_$n"; done` prints nothing, and `ct vr_10_approve_waits_until_the_ask_is_shown` prints `1` |
| REQ-009 | No key binding change and no new dependency: only test expectations of `src/keys.rs` that follow the body height change (Q091) | `BB=$(sed -n 's/^Build base: //p' $F/implementation-summary.md); test -n "$BB" && diff <(git show "$BB:$CR/src/keys.rs" \| sed '/^#\[cfg(test)\]/,$d') <(sed '/^#\[cfg(test)\]/,$d' $CR/src/keys.rs) >/dev/null && git diff --quiet "$BB" -- $CR/Cargo.toml && echo unchanged` prints `unchanged`, so it holds when the only changed lines of `keys.rs` sit inside its test module and fails while no build base is written |
| REQ-010 | `NO_COLOR` and `--ascii` still draw every meaning | `ct vr_03_top_bar_marks_the_active_tab_with_glyphs_alone` (it draws the Mono frame) and `ct vr_10_ascii_draws_a_stand_in_for_every_new_glyph` (it reads `=`, `>` and `+` where the frame holds `━`, `❯` and `┬`) each print `1`. Neither test exists at `5642c84f779`, so both print nothing until the build |
| REQ-011 | The frame fixtures match their packet copies (PD-11) | `diff $CR/design/mockups.md $P/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `diff $CR/design/chat-mockups.md $P/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` print nothing |
| REQ-012 | The crate gate passes | `cargo fmt --check --manifest-path "$CR/Cargo.toml"`, `cargo clippy --locked --manifest-path "$CR/Cargo.toml" --all-targets -- -D warnings` and `bash "$L" "$PWD" cargo test --locked --manifest-path "$CR/Cargo.toml"` all exit 0. `$L` is the suite lock of the build machine, kept outside the repository, so this row runs only there |
| REQ-013 | The manual testing playbook still validates with 58 scenarios | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| REQ-014 | 020.008's harness takes the after set | `ls $F/captures/after/emulated/*.png \| wc -l` prints `87` |
| REQ-015 | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '[\|] Unmet [\|]' $F/acceptance-criteria.md` prints nothing |
| REQ-016 | The Orca section of the notices exists | `rg -c '^## Orca$' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints `1` and `rg -c 'Lovecast' .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` prints at least `1` and `sed -n '/^## Orca$/,/^## /p' $TP \| rg -c 'Permission is hereby granted'` prints `1` |
| REQ-017 | The phone grids are drawn and proven | `for t in vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows vr_15_landscape_draws_every_screen_without_a_cut_key vr_15_a_turn_redraws_the_whole_frame; do test "$(ct $t)" = 1 \|\| echo "no $t"; done` prints nothing |
| REQ-018 | The phone key rail works | `ct vr_16_` prints at least `1`, feeding the exact bytes the Orca app sends through a pseudo-terminal at 46x36 |
| REQ-019 | The phone after set exists | `ls $F/captures/after-phone/*.png \| wc -l` prints `14` |
| REQ-020 | The operator has checked the app on a real phone | `sed -n '/^### Gates$/,/^### /p' $F/implementation-summary.md \| rg -c '^Phone check: .+, portrait [0-9]+x[0-9]+ and landscape [0-9]+x[0-9]+, (pass\|fail)'` prints `1`, a line under `### Gates` that names the device, the two grids read on the phone and the result |
| REQ-021 | The current app's screenshots are in the skill folder and kept current | `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/desktop/*.png \| wc -l` prints `87`, `ls .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/mobile/*.png \| wc -l` prints `14` and `rg -c '^(Head\|bots-ui\|font): ' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `3` |
| REQ-022 | The parent amendments of Phase 1b are in place: the 020 parent's phase map names this child and 020.010, its PD-1 names this child, 020.002 waits for it, the 003 parent's row 20 names ten children and its waits rows name this child, and Q075 to Q078 and Q082 to Q085 exist | `rg -c '^### Q0(7[5-8]\|8[2-5])$' $P/decision-record.md` prints `8`, `rg -c '^[\|] 10 [\|] .010-ui-architecture/' $N/spec.md` prints `1`, `rg -c '^[\|] 9 [\|] .009-visual-redesign/' $N/spec.md` prints `1`, `rg -c '^[\|] PD-1 [\|].*020\.009' $N/spec.md` prints `1`, `rg -c '020\.009' $N/002-status-signals/spec.md` prints at least `1`, `rg -c '^[\|] 20 [\|] .*ten children' $P/spec.md` prints `1` and `rg -c '^[\|] 020\.009 [\|]' $P/spec.md` prints `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The four areas are designed with Current, Target and Change, toward Orca, for the Orca mobile app's terminal and in type and conversation text close to Claude Code.
- **SC-002**: The operator approves the mockups and the approval line reads Met.
- **SC-003**: Every build row of VR-01 to VR-10 and VR-14 to VR-16 has its passing `vr_` test.
- **SC-004**: No key binding and no dependency changes, and no behaviour changes except VR-10's approve guard (Q082). Only the test expectations of `src/keys.rs` that follow the body height change move (Q091), which is no binding, footer label or key behaviour.
- **SC-005**: The crate gate and the playbook validator pass.
- **SC-006**: The after set and the phone after set exist.
- **SC-007**: Strict validation passes and no acceptance row reads Unmet.
- **SC-008**: The operator has checked the app on a real phone.
- **SC-009**: The current app's screenshots live in the skill folder and are kept current.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The operator's approval of the mockups | Phase 3 cannot open | D8. The coordinator asks with `compare.html`, a change request revises the sheet and the mockups and asks again |
| Dependency | 020.010 cut 1 merged, after 019.003 closed or released (PD-15) | The crate is held | D3 and Q084 |
| Dependency | 020.008 merged | Phase 1b cannot amend the parents | Merged into this branch at `5fef2225ede`. `compare.html` uses local copies of its retaken before PNGs |
| Risk | The frame fixtures change everywhere | High: every frame snapshot test moves | Each row updates the crate frame documents with their packet copies and the tests its Breaks column lists in its own commit, so the suite is green after each commit |
| Risk | The redesign collides with 020.002 to 020.007 | Med | It builds before 020.002, after 020.010 cut 1 (Q084), and visual-spec.md section 13 places every later row in the new look |
| Risk | A light terminal with xterm's 16 colours draws the yellow of the question and working glyphs faintly | Med | P2: every colour repeats a glyph or a word, attention is bold and the 256-colour and truecolor tiers hold 3:1 on light. 005's `light` must keep `needs_you` on the attention role, because the magenta PD-5 gives it would undo the orange dot (T007 carries it) |
| Risk | Outside Activity the sidebar cannot say which bot works | Med | No read is added. Its line is then a last result worded in the past with its age, and `vr_14_sidebar_never_claims_work_from_an_old_read` proves it |
| Risk | The real phone's cell size and the fallback font's glyphs are unproven until T021 | Med | The grids are an estimate from a 7.8 by 15 pt cell, and only a real phone shows how the system font draws `● ◑ ◌ ⊘ ❯ ▌ • ⎿`. T021 is the operator step that reads them, and a wrong cell size moves the grids, not the design |
| Risk | The Orca pin may move | Low | The design cites pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`. A later pin is read again before a lifting row lands, and the notices name the pin they were written at |
| Risk | Fable usage runs out | Med | D5 stops the review and reports it |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A for Phase 1a, and in Phase 3 the draw path gains no allocation per row beyond today's (a card is one `Block`).

### Security
- **NFR-S01**: N/A: no network and no credential.

### Reliability
- **NFR-R01**: The key map stays as it is, and so does every behaviour except VR-10's approve guard (Q082). Only the frame tests, the guard's test and the test expectations of `src/keys.rs` that follow the body height change move (Q091).

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: an empty pane draws no detail text.
- Maximum input: the 24x8 floor draws 3 body rows and one list row, and a panel taller than the body is capped at the body and pages as today.
- Failure path: a warning flag that does not fit the top bar moves to the status row.
- Phone portrait: at 46x36 the top bar collapses, the list takes the body and the four docked detail lines of the selected row sit under one rule above the status row. The bottom 16 rows hold the selected item, the replies and the composer.
- Phone landscape: at 92x12 the body is seven rows, no detail text is drawn, the composer takes one bare row and the approval panel drops its title.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | The design, the parent amendments and the build of VR-01 to VR-17, across `design/`, `evidence/`, the crate `src/` and `tests/`, the two frame documents and their packet copies, the notices and the two capture sets |
| Risk | 12/25 | The frame fixtures change everywhere, so every frame snapshot test moves, the redesign collides with 020.002 to 020.007, and the phone grids wait on a real phone |
| Research | 6/20 | Every design choice is the orchestrator's, recorded as DV-01 to DV-46 in the design |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- Every design choice is the orchestrator's, recorded as DV-01 to DV-46 in the design, and revisable by the operator at the approval.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Abridged from `research/research.md`, which stays the source of truth.

- Verdict: 20 ranked rows (OX-01 to OX-20) bring the app closer to Orca. The first three are a question-first card in Orca's words, centred empty states in Orca's words and Orca's phone hue values, which clear 3 to 1 on dark and light.
- The redesign as built in the mockups fixes the chrome and the framing. It leaves most of a large screen empty, which OX-02, OX-04, OX-05, OX-07 and OX-08 answer from reads the app already makes.
- Literal Orca parts are MIT at pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe` and need an entry in `THIRD_PARTY_NOTICES.md`. The Orca name and logo, third-party icons and bot-to-bot hand-off surfaces are rejected.
- OX-13 changes footer labels, so it waits for 020.001. No row adds a dependency or a binding.
- Coverage: no trusted lineage answered the Orca mobile question, the context-repo question or the mapping question. The report says what its author verified for each.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
