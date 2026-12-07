---
title: "bots-tui tests/panes: the pane test modules"
description: "The pane test modules that draw each screen body at 80x24 and 120x40 and compare it against the frame fixtures."
trigger_phrases:
  - "bots-tui pane tests"
  - "pane frame fixtures"
version: 1.0.0.0
---

# bots-tui tests/panes: the pane test modules

---

## 1. OVERVIEW

This folder holds the modules of the `panes` integration target. The target root is `../panes.rs`. An integration test file is a crate root, so the root names each module with a `#[path]` attribute and loads `common` beside them.

Every module builds a `State` through the helpers in `support.rs` and draws the pane body or the whole frame on a `TestBackend`. A module that compares against a frame the design fixes goes through `assert_rows` or `assert_body`. The filter and first-run modules read the drawn text instead. A module that needs a payload reads it from `../fixtures/payloads/` through `include_str!`, so the test draws the bytes that file holds.

---

## 2. FILES

| File | What it proves | Tests |
|---|---|---|
| `activity.rs` | The activity pane draws its groups in payload order, leaves an empty group out, reads its caption of counts over the groups, spaces the blocks as far as they fit, scrolls the heading off a three-row body and moves the mark and the page beside the list together. | `activity_groups_draw_in_payload_order`, `activity_body_reads_the_counts_over_its_rows`, `activity_blank_rows_follow_the_blocks_that_fit`, `activity_scrolls_the_heading_off_the_top`, `down_moves_the_mark_and_the_detail` |
| `budget.rs` | A payload of 2,000 rows costs only the lines the body shows, however far the selection pages. | `two_thousand_rows_visit_at_most_the_body_height`, `two_thousand_rows_draw_under_16ms` |
| `chat.rs` | The chat body draws the transcript's first turn with its facts line and builds no more lines than its window holds. | `chat_body_draws_the_first_message` |
| `clip.rs` | The display-width cut never splits a double-width cell, drops a combining mark with its base and marks the cut with an ellipsis or three dots under `--ascii`. | `clip_never_splits_a_wide_cell` |
| `column.rs` | The column of bots: the full pane from 132 columns, the one-line compact column from 107, no column below that, and every bot the checkout defines listed, a bot that never ran last with its idle mark. | `from_107_columns_the_compact_column_draws`, `below_107_columns_no_column_draws`, `every_defined_bot_is_listed_and_a_new_one_stands_last`, `a_click_on_a_compact_tile_shows_its_bot`, `a_compact_tile_reads_the_shortest_unique_leading_part` |
| `dl_04.rs` | The top bar row stands on the chrome fill at every width, so the strip reads as the window's own chrome, and a screen whose look draws no fill keeps the row exactly as it drew before. | `dl_04_top_bar_row_carries_the_chrome_fill` |
| `dl_05.rs` | The active tab's run stands on a solid chip in the accent, so the tab reads at a glance while the strip keeps its own fill around it, and a mono screen draws the same words. | `dl_05_active_tab_run_stands_on_the_page` |
| `dl_06.rs` | A docked panel stands on the raised surface and keeps its rule on the page, so the panel reads as a sheet lifted off the page while a mono screen draws the words alone. | `dl_06_open_panel_rectangle_is_raised` |
| `dl_07.rs` | The selected row's facts stand on the page in a pane of their own beside a wide list or in the dock under a narrow one, as the list they were read from does, and a mono screen draws no fill. | `dl_07_detail_is_raised_and_the_list_is_not` |
| `dl_08.rs` | A selected row reads as one band from the list's first column to its last on every line of the row, and the band is never the only thing that says which row it is: the focus mark and the bold name stay, and a screen that keeps no fill draws the very same words. | `dl_08_selected_row_is_banded_edge_to_edge` |
| `dl_09.rs` | The needs-you and failed glyphs draw in their state's ink with no chip behind them, in a list row as in the detail, the dock and the sidebar, and a screen that keeps no fill draws the same. | `dl_09_needs_you_and_failed_glyphs_sit_on_a_chip` |
| `dl_10.rs` | An open ask fills its own block of the detail column, every line the question and the words under it wrap to, one column in from the raised sheet's edges and with no border. The dock, the whole detail page and a closed item draw no ask fill, and a mono screen keeps none. | `dl_10_open_ask_is_filled_with_no_border` |
| `dl_11.rs` | A reply that holds a web address writes a whole hyperlink pair into every cell the address covers, so any part of the address a redraw paints still opens and closes on the page it named. Taking the pairs out of every cell leaves the frame the same one drawn with no link at all, so a link adds a target and never a glyph. An address of another scheme, a mono screen and an ASCII screen each write no sequence, so nothing a payload holds hands the terminal a target the link pass never vetted. | `dl_11_an_http_url_carries_an_osc8_pair`, `dl_11_other_schemes_mono_and_ascii_write_none` |
| `dl_12.rs` | A picked theme decides the surface polarity, so a page measured on the other side of mid grey never leaves the theme's inks on a surface they were not chosen against. | `dl_12_theme_flag_overrides_the_query`, `dl_12_no_color_beats_theme_for_surfaces`, `dl_12_a_live_theme_switch_flips_the_pairs`, `dl_12_theme_dark_on_a_light_reply_keeps_dark` |
| `dl_15.rs` | The chat composer stands on the page between its two rules inside the pane, its rules and every input row keeping no fill, while a mono screen draws the same words and the bot picker, which keeps no composer, raises nothing. | `dl_15_composer_stands_on_the_raised_pair` |
| `dl_16.rs` | The chat transcript stands on the page inside the pane's rule: no exchange, no blank row between two exchanges and no failed reply draws a fill of its own, at the richest tier and under mono, so the prompt and reply marks alone tell the turns apart. | `dl_16_the_transcript_stands_on_the_page` |
| `dl_17.rs` | The welcome block the chat pane centres while the chosen bot's conversation holds no turn keeps the page inside the pane's rule, as the transcript it waits for does, its blank row and its key lines included. A mono screen keeps no fill, so the words alone carry the block. | `dl_17_welcome_block_stands_on_the_raised_pair` |
| `filter.rs` | The `filter <text>` command narrows a list tab's rows and a bare `filter` clears it. A filter that keeps no row names itself in the title and says nothing matches. A filtered routines list moves only over the rows it keeps. | `io_25_filter_on_activity_draws_only_matching_bot_ids`, `io_25_filter_alone_clears_it`, `io_25_filter_that_matches_nothing_says_so`, `io_25_filter_on_routines_moves_only_over_shown_rows` |
| `first_run.rs` | The check page the three list panes draw while the repository holds no bot: what answered, what is missing, how to install the first bot and the `bots setup` command, plus a repository with a bot, a status read that has not landed and the ascii flag. | `io_30_a_repository_with_no_bot_draws_the_check_page`, `fs_09_the_first_run_page_names_bots_setup`, `io_30_a_repository_with_a_bot_never_draws_it`, `io_30_the_index_line_says_built_when_it_is`, `io_30_no_status_read_draws_no_check_page`, `io_30_the_check_page_is_ascii_under_the_flag` |
| `fold.rs` | The quiet Activity groups, Scheduled, Done, Stopped and Recurring, draw folded to one heading line, and a folded heading opens while the selection stands on it or inside its group. | `the_quiet_groups_draw_folded`, `a_selected_heading_opens_its_group`, `a_click_on_a_folded_heading_opens_it`, `ascii_folds_draw_plus_and_minus`, `a_list_that_fits_draws_every_group_open` |
| `ground.rs` | A colour-scheme report the terminal sends while the screen runs redraws the frame for that side, so the frame follows a switch between light and dark at once, and a theme named at start ignores it. | `a_scheme_report_redraws_the_frame_for_its_side`, `a_silent_start_follows_a_report_too`, `a_theme_named_at_start_ignores_a_scheme_report` |
| `inbox.rs` | An expired row, an answered row and an unknown state word each draw dimmed with no gutter mark and no answer key. | `inbox_rows_match_the_frame`, `expired_item_draws_dimmed_without_answer_key`, `answered_row_draws_its_outcome_word`, `unknown_state_draws_dimmed_without_answer_key` |
| `markers.rs` | Every run state draws its own marker in the marker column, in both glyph sets, and a row holds no state word, so the page beside the list names an empty state `missing`. | `panes_draw_the_ascii_markers`, `scheduled_recurring_and_unknown_carry_their_own_glyph` |
| `reorder.rs` | A selection keyed by row id survives a poll that reorders the payload, and falls to the row nearest its old place when its item leaves. | `selection_survives_reorder` |
| `routines.rs` | A routine draws its bot id, its sentence and its state line on three of its four lines, and the empty pane says what a routine is. | `routine_row_draws_bot_id_sentence_and_state`, `routines_empty_line_says_what_a_routine_is` |
| `sanitize.rs` | A control character or a bidi override in a payload is replaced before it reaches a cell. | `control_characters_never_reach_the_buffer` |
| `snapshot.rs` | Every whole frame the table names matches the design at 80x24 and 120x40, the filtered command menu frame included, and every correction names a frame the table draws. | `frames!` expands each table row into `<name>_80x24` and `<name>_120x40`, and `corrections_name_only_real_frames` checks the corrections |
| `states.rs` | Each data pane names the verb it waits on while loading, a failed read keeps the rows and marks the pane stale and every state frame matches. | `loading_draws_a_named_line`, `error_keeps_rows_and_sets_stale`, `every_state_frame_matches` |
| `support.rs` | The shared helpers: the fixture readers, the state builders, the key press, the two draw calls and the frame comparison. | `NOW`, `now`, `activity_fixture`, `inbox_fixture`, `routines_fixture`, `status_fixture`, `chat_fixture`, `eight`, `surface_of`, `bump`, `base`, `land`, `fail`, `land_stale`, `PANE_FRAMES`, `press`, `frame_state`, `draw_body`, `draw_frame`, `Correction`, `CORRECTIONS`, `expected_frame`, `assert_rows`, `assert_body` |
| `wide.rs` | The page beside the list reads as text with no border from 100 columns, the column of bots arrives from 132 columns with its divider and its two lines per bot, the 46x36 portrait phone docks the selected row in its bottom rows and the 92x12 landscape cuts no key. | `detail_draws_as_a_text_column_at_120`, `vr_14_sidebar_draws_from_132_columns_and_takes_no_key`, `vr_14_sidebar_line_follows_the_first_rule_that_applies`, `vr_14_sidebar_never_claims_work_from_an_old_read`, `vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows`, `vr_15_landscape_draws_every_screen_without_a_cut_key`, `vr_15_a_turn_redraws_the_whole_frame` |

`support.rs` opens with `#![allow(dead_code)]` because a module uses only the helpers it needs, and the target compiles every module together.

The six `vr_` tests in `wide.rs` prove, one line each:

- `vr_14_sidebar_draws_from_132_columns_and_takes_no_key` the column of bots arrives at 132 columns, a 131-column body and a status read with no bot draw no column at all, the divider runs down every body row and joins the rule above, and a Down press still moves the list's selection.
- `vr_14_sidebar_line_follows_the_first_rule_that_applies` a bot's second line says the first thing that holds for it, so a failed exit reads `Run failed`, a parked run or a run with no class reads `Run ended`, a bot that never ran reads `No run yet` and a failed exit is never dressed as an ending.
- `vr_14_sidebar_never_claims_work_from_an_old_read` a bot reads as working only from an Activity read inside the freshness window, and an old or a missing read leaves its last run in the past on the Inbox, Routines and Chat tabs.
- `vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows` the bottom 16 rows of the 46x36 frame hold the selected row's first detail line under its rule, the chat composer and the newest facts, the first reply of an open approval or the title of an empty Activity page.
- `vr_15_landscape_draws_every_screen_without_a_cut_key` 92x12 docks no detail, gives the chat one bare composer row, drops the approval title and keeps both key lines whole.
- `vr_15_a_turn_redraws_the_whole_frame` a redraw after the terminal changes size paints every cell, so the frame that returns to 46x36 equals a fresh draw of that size.

---

## 3. INPUTS

`support.rs` reads each payload from `../fixtures/payloads/` through `include_str!`, by name.

| Fixture | Reader | What it holds |
|---|---|---|
| [`activity.json`](../fixtures/payloads/activity.json) | `activity_fixture` | The activity groups and their rows, the sample the activity frames are drawn from. |
| [`inbox.json`](../fixtures/payloads/inbox.json) | `inbox_fixture` | The open and expired items the inbox frames are drawn from. |
| [`routines.json`](../fixtures/payloads/routines.json) | `routines_fixture` | The routines the routines frames are drawn from. |
| [`status.json`](../fixtures/payloads/status.json) | `status_fixture` | The status payload every state starts from. |
| [`chat-transcript.json`](../fixtures/payloads/chat-transcript.json) | `chat_fixture` | The transcript the chat body draws. |

The frames come from `../../design/mockups.md`, loaded through `../common/frames.rs`. `load_frame` finds a frame by its `### <heading>` line and its `**<cols>x<rows>**` size line, checks the block holds exactly that many rows and that no line is wider than the column count and pads every line to the full width. `expected_frame` then applies the `CORRECTIONS` rows for that heading and size before the comparison.

The headings this target compares are the sixteen shell and state frames and the filtered command menu from the `frames!` table in `snapshot.rs`, and the answered inbox row `inbox.rs` compares through `assert_body`. `support.rs` lists the fifteen frames and the answered row in `PANE_FRAMES`, and the `golden` target adds the palette frame to those sixteen. `chat-mockups.md` is not read here, because `chat.rs` checks the drawn text rather than a whole frame.

---

## 4. THE IGNORED TIMING TEST

`two_thousand_rows_draw_under_16ms` in `budget.rs` is ignored by default. Its attribute gives the reason:

```text
#[ignore = "a timing check the operator runs locally, so a loaded runner cannot fail the gate"]
```

The test lands the payload of 2,000 rows on the activity tab, draws one warm-up frame, then times ten draws of the whole frame through `screens::draw` on a `TestBackend` at 120x40. It asserts the slowest draw stays under `Duration::from_millis(16)`, the budget for one 60 Hz frame, and prints every sample so a slow run shows which draw went over.

Run it on a quiet machine. A loaded runner can push a draw past the budget without the screen being slower.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes -- --ignored two_thousand_rows_draw_under_16ms
```

Expected result for the first command: a `test result: ok` line that also reports the ignored test, and exit 0.

The second command runs the timing test locally, on a quiet machine.

---

## 6. RELATED

- [`../README.md`](../README.md) the crate integration tests
- [`../common/README.md`](../common/README.md) the shared frame loader
- [`../fixtures/payloads/README.md`](../fixtures/payloads/README.md) the payload samples
- [`../../design/README.md`](../../design/README.md) the frame fixtures
