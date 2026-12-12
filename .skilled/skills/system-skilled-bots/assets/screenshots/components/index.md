---
title: "Component reference"
description: "The 36 visual parts of the bots-ui terminal screen, each with its file, its inputs, its gallery states and the style roles it reads."
trigger_phrases:
  - "bots ui components"
  - "terminal component library"
  - "bots ui component pictures"
importance_tier: "normal"
contextType: "reference"
version: 1.0.11.0
---

# Component reference

Every picture of a single drawn component in the published set, and what it was drawn from.

## 1. OVERVIEW

### Purpose

This page records the component gallery pictures: one picture per drawn component, with the head and font they were drawn from.

### Usage

Open a picture from the table below. Redraw the set with `BOTS_GALLERY_NERD_FONT=1 cargo test --test gallery` after a change to a component's cells or its 16-colour inks.

### Run record

Head: a2e3ffb31c732caf0ecad031cfdd4414e55749d4
font: JetBrainsMono Nerd Font 14, the fallbacks Menlo 14 and Apple Symbols 14, one cell line plus two pixels

Every visual part of the screen is one file in the component folder, holding plain functions that read their look from the style sheet by role. The gallery draws every state of every part with `BOTS_GALLERY_NERD_FONT=1 cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture`. Each picture is one component's gallery file, drawn from the screen code committed together with it. That code carries the `BOTS_GALLERY_NERD_FONT` option, which `tests/gallery.rs` lacks at `cd94e5bc204`, and screen code `cd94e5bc204` does not hold, so a checkout of `cd94e5bc204` or older cannot redraw them. Six pictures show that code: `health-page.png` draws a part `cd94e5bc204` has no file for, `activity-row.png` and `pane-frame.png` show a working row counting how long its run has worked where `cd94e5bc204` drew `now`, `help-panel.png` lists the `Alt+S` health key, and `palette-confirm.png` counts 17 menu entries, that key among them, where `cd94e5bc204` counted 16. All 36 were redrawn together in one gallery run from that screen code. `health-page.png` is new. Of the 35 published before, eight changed bytes and were replaced: the five above besides `health-page.png`, and `chat-status.png`, `composer.png` and `welcome.png`, which earlier in the same change gained their icons. The other 27 came out byte-identical. To redraw them, check out the commit that adds these pictures or any later one. Each gallery `.ans` file became its picture through `render.py <in.ans> <out.png>`, the 14-point renderer of the capture harness copy kept in this change's spec folder (`specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/scratch/capture/render.py`). Its cell is 8 by 22 pixels, so the 80-column composer gallery, 35 rows tall, is 640 by 770. The terminal shots use `render_wide.py` beside it instead. A picture is not a proof, because a font differs by machine. The golden is the proof. No gallery entry is drawn on a phone grid, so every picture sits in `desktop/`. The variable turns the Nerd Font icons on the way `--nerd-font` does for the screen, so the bot icon in `composer`, `pane_frame` and `welcome` and the branch icon in `chat_status` show. Without the variable the gallery draws with the plain look and no icon. On 2026-12-11 the gallery was run again at `a2e3ffb31c7` and all 36 pictures re-rendered: 32 came out byte-identical and four were replaced. `help-panel.png` now lists `Alt+T theme`, `palette-panel.png` counts 19 menu entries, and `header.png` and `tab-bar.png` drop the read age, because the tab strip now shows the shown tab's own read time and the gallery fixture gives its tabs none.

Inputs are the arguments besides the area, the look and the width.

| # | Component | File | Inputs | States | Roles | Picture |
|---|---|---|---|---|---|---|
| 1 | header | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` | state | full, stale flag, status failed, listener down, waiting elsewhere, flag overflow (6) | app_title, flag_failed, flag_stale, separator | [header.png](./desktop/header.png) |
| 2 | tab_bar | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs` | active tab, width | every tab labelled, active tab only, digits only, an unseen run (4) | tab, tab_active, tab_open, tab_close | [tab-bar.png](./desktop/tab-bar.png) |
| 3 | rule | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | width | focused with counts, quiet, a long title (3) | rule | [rule.png](./desktop/rule.png) |
| 4 | too_small | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs` | none | one (1) | note | [too-small.png](./desktop/too-small.png) |
| 5 | pane_frame | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_frame.rs` | body, composer | narrow, wide list, wide chat, open chat (4) | divider, detail | [pane-frame.png](./desktop/pane-frame.png) |
| 6 | pane_title | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | state, pane | plain, stale, filtered (3) | pane_title, separator | [pane-title.png](./desktop/pane-title.png) |
| 7 | group_heading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/group_heading.rs` | text | plain, clipped, folded, open, selected (5) | group_heading | [group-heading.png](./desktop/group-heading.png) |
| 8 | status_mark | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_mark.rs` | run state | needs you, working, scheduled, done, stopped, failed, recurring, unknown (8) | mark_*, the run glyphs | [status-mark.png](./desktop/status-mark.png) |
| 9 | activity_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/activity_row.rs` | row, selected | needs you, working, scheduled, done, stopped, failed, recurring, unknown, selected, failed with a reason, working with progress, done and not yet seen (12) | row, row_selected, focus_mark, bot_column, activity_state_column | [activity-row.png](./desktop/activity-row.png) |
| 10 | inbox_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/inbox_row.rs` | item, selected | open, expired, answered, open selected, expired selected (5) | row, row_closed, row_selected, mark_needs_you, needs_you, focus_mark, bot_column, inbox_state_column, inbox_time_column | [inbox-row.png](./desktop/inbox-row.png) |
| 11 | routine_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/routine_row.rs` | routine, selected, line | idle, selected (2) | row, row_selected, focus_mark | [routine-row.png](./desktop/routine-row.png) |
| 12 | picker_row | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/picker_row.rs` | row, marked | bot, bot marked, conversation, conversation marked (4) | row, row_selected, focus_mark | [picker-row.png](./desktop/picker-row.png) |
| 13 | detail_block | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | the selected row | activity, inbox, inbox with a grant, routine, chat, none (6) | detail, detail_label, chat_detail_label, separator | [detail-block.png](./desktop/detail-block.png) |
| 14 | turn | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | message | human, human wrapped, human unanswered, bot done, bot list, bot needs you, bot failed, unknown role (8) | turn_label, turn_text, mark_*, arrow_to | [turn.png](./desktop/turn.png) |
| 15 | scroll_marker | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | count | earlier, newer whole, newer short, newer bare, below whole, below bare (6) | note, arrow_up, arrow_down | [scroll-marker.png](./desktop/scroll-marker.png) |
| 16 | working_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | bot, elapsed | one (1) | mark_working, ellipsis | [working-line.png](./desktop/working-line.png) |
| 17 | composer | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | draft, caret, width | idle, typing empty, typing, several rows, bare, bare wrapped, sending (7) | composer, composer_rule, composer_rule_typing, hint, composer_prompt | [composer.png](./desktop/composer.png) |
| 18 | loading | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/loading.rs` | pane | before first read (1) | note, ellipsis | [loading.png](./desktop/loading.png) |
| 19 | error_body | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/error_body.rs` | error | with a line, without a line (2) | note | [error-body.png](./desktop/error-body.png) |
| 20 | empty_state | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs` | kind | activity, inbox, routines, no bot, no bots, no messages, filter miss, nothing selected (8) | note | [empty-state.png](./desktop/empty-state.png) |
| 21 | first_run | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs` | state | index built, index missing (2) | note, the run glyphs | [first-run.png](./desktop/first-run.png) |
| 22 | status_line | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | state, width | keys alone, failure, failure with re-run, notice, exit hint, exit hint with a draft, blank (7) | status, status_failed | [status-line.png](./desktop/status-line.png) |
| 23 | footer_keys | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | state, width | list, needs-you row, inbox, chat, typing, answer panel, palette, help, shortened (9) | footer, separator | [footer-keys.png](./desktop/footer-keys.png) |
| 24 | panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/panel.rs` | title, hidden rows above and below | plain, above, below, both (4) | panel, borders.panel, arrow_up, arrow_down | [panel.png](./desktop/panel.png) |
| 25 | overlay_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/overlay_panel.rs` | overlay, layout | decision, choice, typing, sending, refused, gone, grant, grant confirm, re-run, scrolled (10) | panel, panel_sending, panel_refused, overlay_mark | [overlay-panel.png](./desktop/overlay-panel.png) |
| 26 | palette_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_panel.rs` | state | all, filtered, no match, none armed, scrolled (5) | panel, row_selected, focus_mark, palette_name | [palette-panel.png](./desktop/palette-panel.png) |
| 27 | palette_confirm | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/palette_confirm.rs` | verb, bot | in the palette, compact (2) | panel | [palette-confirm.png](./desktop/palette-confirm.png) |
| 28 | help_panel | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/help_panel.rs` | state | whole, scrolled (2) | panel, arrow_up, arrow_down | [help-panel.png](./desktop/help-panel.png) |
| 29 | highlight | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/highlight.rs` | line tag, line | rust, diff (2) | md_block, code_keyword, code_string, code_comment, code_number, code_added, code_removed | [highlight.png](./desktop/highlight.png) |
| 30 | markdown | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | rendered line, highlight | inline, block, quote, tasks, table and rule (3) | turn_text, md_bold, md_italic, md_code, md_heading, md_bullet, md_block, code_keyword, code_string, code_comment | [markdown.png](./desktop/markdown.png) |
| 31 | selection_mark | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/selection_mark.rs` | the covered cells | two rows (1) | selection | [selection-mark.png](./desktop/selection-mark.png) |
| 32 | sidebar | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/sidebar.rs` | state, shown bot, width, rows | four bots, an unseen run, beside the pane, a bot that never ran, compact, compact with shared letters (6) | row, row_meta, row_selected, tile, tab_underline, mark_needs_you, mark_failed | [sidebar.png](./desktop/sidebar.png) |
| 33 | theme_list | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/theme_list.rs` | state | four themes, mono alone (2) | pane_title, row, row_selected, focus_mark | [theme-list.png](./desktop/theme-list.png) |
| 34 | welcome | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | state, form, width | ready, loading, refused, no bot, folded (5) | row, row_meta, row_selected | [welcome.png](./desktop/welcome.png) |
| 35 | chat_status | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/chat_status.rs` | state, width | wide, narrow, no branch (3) | hint, mark_needs_you, the branch icon | [chat-status.png](./desktop/chat-status.png) |
| 36 | health_page | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/health_page.rs` | state | blocks, calm (2) | panel, pane_title, row, row_selected, flag_failed, hint, separator | [health-page.png](./desktop/health-page.png) |
