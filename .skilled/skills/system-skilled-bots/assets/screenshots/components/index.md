---
title: "Component reference"
description: "The 35 visual parts of the bots-ui terminal screen, each with its file, its inputs, its gallery states and the style roles it reads."
trigger_phrases:
  - "bots ui components"
  - "terminal component library"
  - "bots ui component pictures"
importance_tier: "normal"
contextType: "reference"
version: 1.0.3.0
---

# Component reference

Head: 2a9388c5ad0f7fac43cebe9bb1411d8e4cc9d806
font: Menlo 14, the fallback Apple Symbols 14, one cell line plus two pixels

Every visual part of the screen is one file in the component folder, holding plain functions that read their look from the style sheet by role. The gallery draws every state of every part with `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture`. Each picture is one component's gallery file rendered at the head above. A picture is not a proof, because a font differs by machine. The golden is the proof. Rows 30 to 35 were rendered later, at `e84cfbc050c6027f02660a0a2b06a960c989c787`, with the same renderer and font, because their components came after the head above. No gallery entry is drawn on a phone grid, so every picture sits in `desktop/`.

Inputs are the arguments besides the area, the look and the width.

| # | Component | File | Inputs | States | Roles | Picture |
|---|---|---|---|---|---|---|
| 1 | header | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` | state | plain, stale, status failed, listener down, flag alone (5) | app_title, flag_failed, flag_stale, separator | [header.png](./desktop/header.png) |
| 2 | tab_bar | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | active tab, width | first active, last active, shortened (3) | tab, tab_active, tab_open, tab_close | [tab_bar.png](./desktop/tab_bar.png) |
| 3 | rule | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | width | one (1) | rule | [rule.png](./desktop/rule.png) |
| 4 | too_small | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs` | none | one (1) | note | [too_small.png](./desktop/too_small.png) |
| 5 | pane_frame | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | body, composer | narrow, wide (2) | divider, detail | [pane_frame.png](./desktop/pane_frame.png) |
| 6 | pane_title | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | state, pane | plain, stale, filtered (3) | pane_title, separator | [pane_title.png](./desktop/pane_title.png) |
| 7 | group_heading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/group_heading.rs` | text | plain, clipped (2) | group_heading | [group_heading.png](./desktop/group_heading.png) |
| 8 | status_mark | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_mark.rs` | run state | needs you, working, scheduled, done, stopped, failed, recurring, unknown (8) | mark_*, the run glyphs | [status_mark.png](./desktop/status_mark.png) |
| 9 | activity_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | row, selected | needs you, working, scheduled, done, stopped, failed, recurring, unknown, selected (9) | row, row_selected, focus_mark, bot_column, activity_state_column | [activity_row.png](./desktop/activity_row.png) |
| 10 | inbox_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs` | item, selected | open, expired, answered, open selected, expired selected (5) | row, row_closed, row_selected, mark_needs_you, needs_you, focus_mark, bot_column, inbox_state_column, inbox_time_column | [inbox_row.png](./desktop/inbox_row.png) |
| 11 | routine_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/routine_row.rs` | routine, selected, line | idle, selected (2) | row, row_selected, focus_mark | [routine_row.png](./desktop/routine_row.png) |
| 12 | picker_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | row, marked | bot, bot marked, conversation, conversation marked (4) | row, row_selected, focus_mark | [picker_row.png](./desktop/picker_row.png) |
| 13 | detail_block | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | the selected row | activity, inbox, inbox with a grant, routine, chat, none (6) | detail, detail_label, chat_detail_label, separator | [detail_block.png](./desktop/detail_block.png) |
| 14 | turn | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | message | human, human unanswered, bot done, bot needs you, bot failed, unknown role (6) | turn_label, turn_text, mark_*, arrow_to | [turn.png](./desktop/turn.png) |
| 15 | scroll_marker | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | count | earlier, newer whole, newer short, newer bare (4) | note, arrow_up, arrow_down | [scroll_marker.png](./desktop/scroll_marker.png) |
| 16 | working_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | bot, elapsed | one (1) | mark_working, ellipsis | [working_line.png](./desktop/working_line.png) |
| 17 | composer | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | draft, caret, width | idle, typing empty, typing, several rows, bare, bare wrapped, sending (7) | composer, composer_rule, composer_rule_typing, hint, composer_prompt | [composer.png](./desktop/composer.png) |
| 18 | loading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/loading.rs` | pane | before first read (1) | note, ellipsis | [loading.png](./desktop/loading.png) |
| 19 | error_body | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/error_body.rs` | error | with a line, without a line (2) | note | [error_body.png](./desktop/error_body.png) |
| 20 | empty_state | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs` | kind | activity, inbox, routines, no bot, no bots, no messages, filter miss, nothing selected (8) | note | [empty_state.png](./desktop/empty_state.png) |
| 21 | first_run | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` | state | index built, index missing (2) | note, the run glyphs | [first_run.png](./desktop/first_run.png) |
| 22 | banner | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/banner.rs` | open count, key | one item, several (2) | banner, needs_you, arrow_to | [banner.png](./desktop/banner.png) |
| 23 | status_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | state, width | working count, failure, failure with re-run, notice, exit hint, exit hint with a draft, blank (7) | status, status_failed | [status_line.png](./desktop/status_line.png) |
| 24 | footer_keys | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | state, width | list, inbox, chat, typing, answer panel, palette, help, shortened (8) | footer, separator | [footer_keys.png](./desktop/footer_keys.png) |
| 25 | panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/panel.rs` | title, hidden rows above and below | plain, above, below, both (4) | panel, borders.panel, arrow_up, arrow_down | [panel.png](./desktop/panel.png) |
| 26 | overlay_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/overlay_panel.rs` | overlay, layout | decision, choice, typing, sending, refused, gone, grant, grant confirm, re-run, scrolled (10) | panel, panel_sending, panel_refused, overlay_mark | [overlay_panel.png](./desktop/overlay_panel.png) |
| 27 | palette_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | state | all, filtered, no match, none armed, scrolled (5) | panel, row_selected, focus_mark, palette_name | [palette_panel.png](./desktop/palette_panel.png) |
| 28 | palette_confirm | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_confirm.rs` | verb, bot | in the palette, compact (2) | panel | [palette_confirm.png](./desktop/palette_confirm.png) |
| 29 | help_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | state | whole, scrolled (2) | panel, arrow_up, arrow_down | [help_panel.png](./desktop/help_panel.png) |
| 30 | highlight | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/highlight.rs` | line tag, line | rust, diff (2) | md_block, code_keyword, code_string, code_comment, code_number, code_added, code_removed | [highlight.png](./desktop/highlight.png) |
| 31 | markdown | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | rendered line, highlight | inline, block (2) | turn_text, md_bold, md_italic, md_code, md_heading, md_bullet, md_block, code_keyword, code_string, code_comment | [markdown.png](./desktop/markdown.png) |
| 32 | selection_mark | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/selection_mark.rs` | the covered cells | two rows (1) | selection | [selection_mark.png](./desktop/selection_mark.png) |
| 33 | sidebar | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | state, shown bot, width, rows | four bots, beside the pane (2) | row, row_meta, row_selected, tile, tab_underline, mark_needs_you, mark_failed | [sidebar.png](./desktop/sidebar.png) |
| 34 | theme_list | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/theme_list.rs` | state | four themes, mono alone (2) | pane_title, row, row_selected, focus_mark | [theme_list.png](./desktop/theme_list.png) |
| 35 | welcome | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | state, form, width | ready, loading, refused, no bot, folded (5) | row, row_meta, row_selected | [welcome.png](./desktop/welcome.png) |
