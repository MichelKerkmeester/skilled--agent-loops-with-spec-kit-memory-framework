---
title: "Component reference"
description: "The 29 visual parts of the bots-ui terminal screen, each with its file, its inputs, its gallery states and the style roles it reads."
trigger_phrases:
  - "bots ui components"
  - "terminal component library"
importance_tier: "normal"
contextType: "reference"
version: 1.0.1.0
---

# Component reference

Head: 2968ed84e63be1641234a776648e061cd484221d
font: SF Mono Medium 15, line height 1

Every visual part of the screen is one file in the component folder, holding plain functions that read their look from the style sheet by role. The gallery draws every state of every part with `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture`. The pictures are taken after the 020.009 redesign, so until then the picture column reads after 020.009.

Inputs are the arguments besides the area, the look and the width.

| # | Component | File | Inputs | States | Roles | Picture |
|---|---|---|---|---|---|---|
| 1 | header | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` | state | plain, stale, status failed, listener down, flag alone (5) | app_title, flag_failed, flag_stale, separator | after 020.009 |
| 2 | tab_bar | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | active tab, width | first active, last active, shortened (3) | tab, tab_active, tab_open, tab_close | after 020.009 |
| 3 | rule | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | width | one (1) | rule | after 020.009 |
| 4 | too_small | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs` | none | one (1) | note | after 020.009 |
| 5 | pane_frame | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | body, composer | narrow, wide (2) | divider, detail | after 020.009 |
| 6 | pane_title | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | state, pane | plain, stale, filtered (3) | pane_title, separator | after 020.009 |
| 7 | group_heading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/group_heading.rs` | text | plain, clipped (2) | group_heading | after 020.009 |
| 8 | status_mark | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_mark.rs` | run state | needs you, working, scheduled, done, stopped, failed, recurring, unknown (8) | mark_*, the run glyphs | after 020.009 |
| 9 | activity_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | row, selected | needs you, working, scheduled, done, stopped, failed, recurring, unknown, selected (9) | row, row_selected, focus_mark, bot_column, activity_state_column | after 020.009 |
| 10 | inbox_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs` | item, selected | open, expired, answered, open selected, expired selected (5) | row, row_closed, row_selected, mark_needs_you, needs_you, focus_mark, bot_column, inbox_state_column, inbox_time_column | after 020.009 |
| 11 | routine_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/routine_row.rs` | routine, selected, line | idle, selected (2) | row, row_selected, focus_mark | after 020.009 |
| 12 | picker_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | row, marked | bot, bot marked, conversation, conversation marked (4) | row, row_selected, focus_mark | after 020.009 |
| 13 | detail_block | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | the selected row | activity, inbox, inbox with a grant, routine, chat, none (6) | detail, detail_label, chat_detail_label, separator | after 020.009 |
| 14 | turn | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | message | human, human unanswered, bot done, bot needs you, bot failed, unknown role (6) | turn_label, turn_text, mark_*, arrow_to | after 020.009 |
| 15 | scroll_marker | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | count | earlier, newer whole, newer short, newer bare (4) | note, arrow_up, arrow_down | after 020.009 |
| 16 | working_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | bot, elapsed | one (1) | mark_working, ellipsis | after 020.009 |
| 17 | composer | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | draft, caret, width | idle, typing empty, typing, several rows, bare, bare wrapped, sending (7) | composer, composer_rule, composer_rule_typing, hint, composer_prompt | after 020.009 |
| 18 | loading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/loading.rs` | pane | before first read (1) | note, ellipsis | after 020.009 |
| 19 | error_body | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/error_body.rs` | error | with a line, without a line (2) | note | after 020.009 |
| 20 | empty_state | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs` | kind | activity, inbox, routines, no bot, no bots, no messages, filter miss, nothing selected (8) | note | after 020.009 |
| 21 | first_run | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` | state | index built, index missing (2) | note, the run glyphs | after 020.009 |
| 22 | banner | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/banner.rs` | open count, key | one item, several (2) | banner, needs_you, arrow_to | after 020.009 |
| 23 | status_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | state, width | working count, failure, failure with re-run, notice, exit hint, exit hint with a draft, blank (7) | status, status_failed | after 020.009 |
| 24 | footer_keys | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | state, width | list, inbox, chat, typing, answer panel, palette, help, shortened (8) | footer, separator | after 020.009 |
| 25 | panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/panel.rs` | title, hidden rows above and below | plain, above, below, both (4) | panel, borders.panel, arrow_up, arrow_down | after 020.009 |
| 26 | overlay_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/overlay_panel.rs` | overlay, layout | decision, choice, typing, sending, refused, gone, grant, grant confirm, re-run, scrolled (10) | panel, panel_sending, panel_refused, overlay_mark | after 020.009 |
| 27 | palette_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | state | all, filtered, no match, none armed, scrolled (5) | panel, row_selected, focus_mark, palette_name | after 020.009 |
| 28 | palette_confirm | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_confirm.rs` | verb, bot | in the palette, compact (2) | panel | after 020.009 |
| 29 | help_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | state | whole, scrolled (2) | panel, arrow_up, arrow_down | after 020.009 |
