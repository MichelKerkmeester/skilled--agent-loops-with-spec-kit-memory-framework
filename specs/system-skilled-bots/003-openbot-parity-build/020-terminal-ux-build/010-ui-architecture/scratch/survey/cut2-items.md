Read at 2c389fca444 by items.py.

Each row lists one top-level item of that file. First and Last are 1-based line
numbers and both are inclusive, so cutting First to Last moves the whole item and
leaves the rest of the file in place. A row starts at the item's first doc comment
or attribute, so a cut never strands an attribute above the line it guards.

## state.rs

- path: `.skilled/crates/bots-tui/src/state.rs`
- lines (wc -l): 9622
- first `#[cfg(test)]`: 6702

| # | First | Last | Kind | Vis | Name |
| --- | --- | --- | --- | --- | --- |
| 1 | 30 | 31 | type | pub | EpochMs |
| 2 | 33 | 36 | const | pub | GRANT_HOURS |
| 3 | 38 | 39 | const | pub | FINISHED_MS |
| 4 | 41 | 43 | const | pub | EXIT_HINT_MS |
| 5 | 45 | 48 | struct | pub | ItemId |
| 6 | 50 | 53 | struct | pub | BotId |
| 7 | 55 | 78 | enum | pub | ActivityKey |
| 8 | 80 | 92 | enum | pub | Tab |
| 9 | 94 | 107 | enum | pub | Surface |
| 10 | 109 | 122 | enum | pub | PaneState |
| 11 | 124 | 137 | struct | pub | Remote |
| 12 | 139 | 146 | struct | pub | Size |
| 13 | 148 | 157 | struct | pub | PaneView |
| 14 | 159 | 176 | struct | pub | Overlay |
| 15 | 178 | 191 | struct | pub | OverlayView |
| 16 | 193 | 206 | enum | pub | Phase |
| 17 | 208 | 215 | enum | pub | DrillOrigin |
| 18 | 217 | 225 | impl | - | impl DrillOrigin |
| 19 | 227 | 240 | struct | pub | Palette |
| 20 | 242 | 249 | struct | pub | ThemeList |
| 21 | 251 | 258 | fn | pub | theme_choices |
| 22 | 260 | 265 | struct | pub | Help |
| 23 | 267 | 279 | struct | pub | ChatSending |
| 24 | 281 | 293 | struct | pub | ChatQueued |
| 25 | 295 | 307 | struct | pub | FileList |
| 26 | 309 | 354 | struct | pub | ChatView |
| 27 | 356 | 363 | impl | - | impl ChatView |
| 28 | 365 | 375 | enum | pub | ChatMode |
| 29 | 377 | 385 | enum | pub | PickerRow |
| 30 | 387 | 396 | struct | pub | RowFilters |
| 31 | 398 | 405 | struct | pub | ExitHint |
| 32 | 407 | 418 | struct | pub | Finished |
| 33 | 420 | 534 | struct | pub | State |
| 34 | 536 | 545 | struct | pub | Toast |
| 35 | 547 | 548 | const | pub | TOAST_MS |
| 36 | 550 | 607 | impl | - | impl Default for State |
| 37 | 609 | 615 | fn | - | utc |
| 38 | 617 | 624 | struct | pub | StatusLine |
| 39 | 626 | 639 | enum | pub | Source |
| 40 | 641 | 650 | enum | pub | Outcome |
| 41 | 652 | 661 | struct | pub | AnsweredRow |
| 42 | 663 | 792 | enum | pub | Msg |
| 43 | 794 | 801 | struct | pub | Read |
| 44 | 803 | 818 | enum | pub | Payload |
| 45 | 820 | 825 | struct | pub | AnswerOk |
| 46 | 827 | 834 | struct | pub | ReadError |
| 47 | 836 | 847 | struct | pub | AnswerError |
| 48 | 849 | 856 | struct | pub | ChatOk |
| 49 | 858 | 865 | struct | pub | ChatError |
| 50 | 867 | 880 | enum | pub | FailKind |
| 51 | 882 | 977 | enum | pub | Effect |
| 52 | 979 | 988 | enum | pub | Scope |
| 53 | 990 | 1003 | enum | pub | Verb |
| 54 | 1005 | 1018 | enum | pub | Command |
| 55 | 1020 | 1027 | struct | pub | MenuEntry |
| 56 | 1029 | 1033 | trait | pub | RowCount |
| 57 | 1035 | 1049 | struct | pub | TextLine |
| 58 | 1051 | 1063 | struct | pub | HistorySearch |
| 59 | 1065 | 1077 | struct | pub | TranscriptSearch |
| 60 | 1079 | 1096 | enum | pub | ChatLine |
| 61 | 1098 | 1104 | struct | - | DraftRow |
| 62 | 1110 | 1118 | impl | - | impl<K> Default for PaneView<K> |
| 63 | 1120 | 1124 | impl | - | impl<T> RowCount for Vec<T> |
| 64 | 1126 | 1130 | impl | - | impl RowCount for StatusPayload |
| 65 | 1132 | 1136 | impl | - | impl RowCount for Transcript |
| 66 | 1138 | 1154 | impl | - | impl<T: RowCount> Remote<T> |
| 67 | 1156 | 1186 | impl | - | impl Tab |
| 68 | 1188 | 1199 | impl | - | impl Verb |
| 69 | 1201 | 1212 | impl | - | impl Command |
| 70 | 1214 | 1252 | impl | - | impl State |
| 71 | 1254 | 1477 | fn | pub | update |
| 72 | 1479 | 1483 | fn | - | mark_touched |
| 73 | 1485 | 1494 | fn | pub | on_tick |
| 74 | 1496 | 1506 | fn | - | tick_exit_hint |
| 75 | 1508 | 1552 | fn | pub | refresh |
| 76 | 1554 | 1596 | fn | - | merge_refresh |
| 77 | 1598 | 1602 | fn | pub | on_resize |
| 78 | 1604 | 1628 | fn | pub | on_fetched |
| 79 | 1630 | 1718 | fn | - | on_read |
| 80 | 1720 | 1732 | enum | - | RowsSnapshot |
| 81 | 1734 | 1743 | fn | - | rows_snapshot |
| 82 | 1745 | 1754 | fn | - | rows_changed |
| 83 | 1756 | 1778 | fn | - | seed_history |
| 84 | 1780 | 1783 | fn | pub | grant_expiry |
| 85 | 1785 | 1829 | fn | pub | on_answered |
| 86 | 1831 | 1835 | fn | pub | send_verb |
| 87 | 1837 | 1873 | fn | pub | on_verb_sent |
| 88 | 1875 | 1894 | fn | pub | on_key |
| 89 | 1896 | 1942 | fn | - | on_wheel |
| 90 | 1944 | 2009 | fn | - | on_click |
| 91 | 2011 | 2019 | fn | - | select_region |
| 92 | 2021 | 2027 | fn | - | press_cell |
| 93 | 2029 | 2047 | fn | - | open_at |
| 94 | 2049 | 2066 | fn | - | select_rows |
| 95 | 2068 | 2084 | fn | - | copy_selection |
| 96 | 2086 | 2102 | fn | - | on_drag |
| 97 | 2104 | 2117 | fn | - | on_multi_click |
| 98 | 2119 | 2151 | fn | - | click_panel |
| 99 | 2153 | 2216 | fn | - | click_chat |
| 100 | 2218 | 2270 | fn | - | click_row |
| 101 | 2272 | 2299 | fn | pub | exit_hint_text |
| 102 | 2301 | 2304 | fn | pub | context_stack |
| 103 | 2306 | 2334 | fn | - | stack_of |
| 104 | 2336 | 2339 | fn | - | stack_with |
| 105 | 2341 | 2344 | fn | - | help_stack |
| 106 | 2346 | 2349 | fn | pub | cond |
| 107 | 2351 | 2394 | fn | - | cond_with |
| 108 | 2396 | 2424 | fn | pub | menu_bot |
| 109 | 2426 | 2489 | fn | pub | palette_listed |
| 110 | 2491 | 2518 | fn | pub | print_text |
| 111 | 2520 | 2558 | fn | - | palette_keys |
| 112 | 2560 | 2579 | fn | pub | palette_armed |
| 113 | 2581 | 2584 | fn | pub | palette_visible |
| 114 | 2586 | 2596 | fn | - | palette_needle |
| 115 | 2598 | 2614 | fn | - | entry_at_word_start |
| 116 | 2616 | 2622 | fn | - | entry_inside_word |
| 117 | 2624 | 2634 | fn | - | arm_first_row |
| 118 | 2636 | 2654 | fn | - | help_labels |
| 119 | 2656 | 2726 | fn | pub | help_groups |
| 120 | 2728 | 2737 | fn | pub | help_title |
| 121 | 2739 | 2761 | fn | pub | help_lines |
| 122 | 2763 | 2791 | fn | pub | help_key_rows |
| 123 | 2793 | 2796 | fn | pub | help_visible |
| 124 | 2798 | 2985 | fn | pub | apply |
| 125 | 2987 | 3001 | fn | - | close_chat_lines |
| 126 | 3003 | 3008 | fn | - | detail_open |
| 127 | 3010 | 3013 | fn | pub | chat_fields_open |
| 128 | 3015 | 3023 | fn | - | selected_row |
| 129 | 3025 | 3034 | fn | - | generation_of |
| 130 | 3036 | 3045 | fn | - | set_in_flight |
| 131 | 3047 | 3105 | fn | - | store_read |
| 132 | 3107 | 3116 | fn | - | mark_read_failed |
| 133 | 3118 | 3130 | fn | - | issue_fetch |
| 134 | 3132 | 3150 | fn | - | issue_chat_fetch |
| 135 | 3152 | 3167 | fn | - | keep_answered_rows |
| 136 | 3169 | 3172 | fn | - | trim_slash |
| 137 | 3174 | 3187 | fn | pub | own_identity |
| 138 | 3189 | 3193 | fn | - | scoped |
| 139 | 3195 | 3220 | fn | - | learn_identity |
| 140 | 3222 | 3236 | fn | - | keep_own_rows |
| 141 | 3238 | 3263 | fn | pub | chat_bots |
| 142 | 3265 | 3290 | fn | pub | picker_rows |
| 143 | 3292 | 3300 | fn | pub | picker_highlighted_row |
| 144 | 3302 | 3311 | fn | pub | start_state |
| 145 | 3313 | 3330 | fn | pub | history_matches |
| 146 | 3332 | 3343 | fn | - | history_preview |
| 147 | 3345 | 3385 | fn | - | history_search_key |
| 148 | 3387 | 3406 | fn | pub | transcript_matches |
| 149 | 3408 | 3422 | fn | - | transcript_search_jump |
| 150 | 3424 | 3498 | fn | - | transcript_search_key |
| 151 | 3500 | 3532 | fn | pub | chat_search_line |
| 152 | 3534 | 3537 | fn | pub | viewer_lines |
| 153 | 3539 | 3542 | fn | pub | viewer_width |
| 154 | 3544 | 3547 | fn | pub | viewer_rows |
| 155 | 3549 | 3552 | fn | pub | viewer_max |
| 156 | 3554 | 3585 | fn | - | viewer_key |
| 157 | 3587 | 3601 | fn | - | early_draft |
| 158 | 3603 | 3608 | fn | - | byte_at |
| 159 | 3610 | 3642 | fn | - | chat_first_choice |
| 160 | 3644 | 3658 | fn | - | start_bot |
| 161 | 3660 | 3664 | fn | - | picker_position |
| 162 | 3666 | 3682 | fn | - | picker_select |
| 163 | 3684 | 3700 | fn | - | reconcile_picker |
| 164 | 3702 | 3717 | fn | - | scroll_help |
| 165 | 3719 | 3926 | fn | pub | on_shell_action |
| 166 | 3928 | 4002 | fn | pub | on_list_action |
| 167 | 4004 | 4113 | fn | pub | on_drill_action |
| 168 | 4115 | 4124 | fn | - | clear_transcript |
| 169 | 4126 | 4139 | fn | - | choose_chat_bot |
| 170 | 4141 | 4152 | fn | pub | on_chat_action |
| 171 | 4154 | 4512 | fn | - | chat_action |
| 172 | 4514 | 4522 | fn | pub | tab_filter |
| 173 | 4524 | 4545 | fn | pub | filtered_view |
| 174 | 4547 | 4618 | fn | pub | reconcile_selection |
| 175 | 4620 | 4639 | fn | pub | clamp_scroll |
| 176 | 4641 | 4650 | fn | - | plain_look |
| 177 | 4652 | 4667 | fn | pub | activity_key |
| 178 | 4669 | 4684 | fn | - | activity_keys |
| 179 | 4686 | 4695 | fn | - | inbox_keys |
| 180 | 4697 | 4706 | fn | - | routine_keys |
| 181 | 4708 | 4721 | enum | pub | ListRow |
| 182 | 4723 | 4751 | fn | pub | list_rows |
| 183 | 4753 | 4780 | fn | pub | row_label |
| 184 | 4782 | 5007 | fn | pub | on_overlay_action |
| 185 | 5009 | 5030 | fn | - | pick_row |
| 186 | 5032 | 5035 | fn | - | max_top |
| 187 | 5037 | 5045 | fn | - | row_shown |
| 188 | 5047 | 5059 | fn | - | range_shown |
| 189 | 5061 | 5076 | fn | - | reveal_row |
| 190 | 5078 | 5102 | fn | - | open_grant_confirm |
| 191 | 5104 | 5109 | fn | - | move_toward_shown |
| 192 | 5111 | 5127 | fn | - | move_range_toward_shown |
| 193 | 5129 | 5147 | fn | - | page_view |
| 194 | 5149 | 5170 | fn | pub | reconcile_overlay |
| 195 | 5172 | 5215 | fn | pub | overlay_on_answered |
| 196 | 5217 | 5236 | fn | - | overlay_on_paste |
| 197 | 5238 | 5255 | fn | - | palette_on_paste |
| 198 | 5257 | 5264 | fn | - | removed_notice |
| 199 | 5266 | 5274 | fn | pub | is_notice |
| 200 | 5276 | 5357 | fn | pub | on_chat_sent |
| 201 | 5359 | 5380 | fn | - | draft_for_send |
| 202 | 5382 | 5392 | fn | - | take_sent_draft |
| 203 | 5394 | 5416 | fn | - | start_chat_send |
| 204 | 5418 | 5425 | fn | pub | chat_queued_line |
| 205 | 5427 | 5442 | fn | - | restore_failed_text |
| 206 | 5444 | 5456 | fn | pub | file_list_filter |
| 207 | 5458 | 5476 | fn | pub | file_list_matches |
| 208 | 5478 | 5542 | fn | - | file_list_key |
| 209 | 5544 | 5548 | fn | pub | file_list_passes |
| 210 | 5550 | 5551 | const | pub | EDITOR_UNSET |
| 211 | 5553 | 5584 | fn | pub | on_editor_done |
| 212 | 5586 | 5600 | fn | - | restore_queued_text |
| 213 | 5602 | 5612 | fn | - | add_send_note |
| 214 | 5614 | 5624 | fn | pub | list_conversations |
| 215 | 5626 | 5653 | fn | pub | on_conversations_listed |
| 216 | 5655 | 5656 | const | - | PASTE_CHIP_LINES |
| 217 | 5658 | 5684 | fn | - | expand_pastes |
| 218 | 5686 | 5699 | fn | - | chip_spans |
| 219 | 5701 | 5754 | fn | - | keep_chips_whole |
| 220 | 5756 | 5794 | fn | - | chat_on_paste |
| 221 | 5796 | 5806 | fn | pub | chat_width |
| 222 | 5808 | 5816 | fn | pub | chat_composer_framed |
| 223 | 5818 | 5819 | const | - | HELD_REASONS |
| 224 | 5821 | 5833 | fn | pub | refusal_of |
| 225 | 5835 | 5848 | fn | pub | refusal_words |
| 226 | 5850 | 5857 | fn | pub | read_failure_text |
| 227 | 5859 | 5872 | fn | pub | chat_held |
| 228 | 5874 | 5882 | fn | pub | chat_captioned |
| 229 | 5884 | 5900 | fn | pub | chat_ask_item |
| 230 | 5902 | 5913 | fn | - | chat_head_rows |
| 231 | 5915 | 5922 | fn | pub | file_list_window |
| 232 | 5924 | 5932 | fn | pub | chat_file_list_rows |
| 233 | 5934 | 5940 | fn | pub | chat_held_step_words |
| 234 | 5942 | 5950 | fn | pub | chat_held_step |
| 235 | 5952 | 5960 | enum | pub | NoticeKey |
| 236 | 5962 | 5984 | fn | pub | chat_notice |
| 237 | 5986 | 5996 | fn | pub | notice_key_label |
| 238 | 5998 | 6006 | fn | - | chat_composer_rows |
| 239 | 6008 | 6019 | fn | pub | chat_transcript_rows |
| 240 | 6021 | 6027 | fn | pub | chat_window_rows |
| 241 | 6029 | 6039 | fn | - | chat_window_rows_one_row |
| 242 | 6041 | 6044 | fn | pub | chat_draft_width |
| 243 | 6046 | 6049 | fn | pub | chat_draft_rows |
| 244 | 6051 | 6062 | fn | pub | chat_draft_drawn_rows |
| 245 | 6064 | 6109 | fn | pub | wrap_draft |
| 246 | 6111 | 6117 | fn | - | draft_byte |
| 247 | 6119 | 6187 | fn | - | readline_edit |
| 248 | 6189 | 6198 | fn | - | line_start |
| 249 | 6200 | 6211 | fn | - | line_end |
| 250 | 6213 | 6230 | fn | pub | draft_caret |
| 251 | 6232 | 6251 | fn | pub | draft_index_at |
| 252 | 6253 | 6320 | fn | - | draft_rows |
| 253 | 6322 | 6323 | const | - | CHAT_TEXT_MAX |
| 254 | 6325 | 6335 | fn | pub | chat_text_lines |
| 255 | 6337 | 6346 | fn | - | chat_text_rows |
| 256 | 6348 | 6352 | fn | - | chat_text_budget |
| 257 | 6354 | 6386 | fn | pub | chat_turn_lines |
| 258 | 6388 | 6394 | fn | pub | wrap |
| 259 | 6396 | 6428 | fn | - | wrap_joined |
| 260 | 6430 | 6441 | fn | pub | elapsed_label |
| 261 | 6443 | 6473 | fn | pub | chat_lines |
| 262 | 6475 | 6486 | fn | - | chat_marker_rows |
| 263 | 6488 | 6572 | fn | pub | chat_window |
| 264 | 6574 | 6585 | fn | pub | chat_max_scroll |
| 265 | 6587 | 6612 | fn | pub | chat_unanswered |
| 266 | 6616 | 6625 | fn | pub | open_count |
| 267 | 6627 | 6636 | fn | pub | bot_count |
| 268 | 6638 | 6647 | fn | pub | working_count |
| 269 | 6649 | 6684 | fn | pub | finished_run |
| 270 | 6686 | 6691 | fn | pub | spinner_moving |
| 271 | 6693 | 6696 | fn | pub | first_run |
| 272 | 6702 | 7667 | mod | - | mod tests (cfg test) |
| 273 | 7669 | 7787 | mod | - | mod on_shell_action (cfg test) |
| 274 | 7789 | 8870 | mod | - | mod on_overlay_action (cfg test) |
| 275 | 8872 | 9326 | mod | - | mod on_chat_action (cfg test) |
| 276 | 9328 | 9413 | mod | - | mod verb_tests (cfg test) |
| 277 | 9415 | 9531 | mod | - | mod conversation_tests (cfg test) |
| 278 | 9533 | 9622 | mod | - | mod named_conversation_tests (cfg test) |

items: 278

## keys.rs

- path: `.skilled/crates/bots-tui/src/keys.rs`
- lines (wc -l): 3101
- first `#[cfg(test)]`: 2195

| # | First | Last | Kind | Vis | Name |
| --- | --- | --- | --- | --- | --- |
| 1 | 17 | 83 | const | pub | THEME_ROWS |
| 2 | 85 | 600 | const | pub | SHELL_ROWS |
| 3 | 602 | 731 | const | pub | LIST_ROWS |
| 4 | 733 | 1050 | const | pub | OVERLAY_ROWS |
| 5 | 1052 | 1542 | const | pub | CHAT_ROWS |
| 6 | 1544 | 1553 | const | pub | MOUSE_LABELS |
| 7 | 1555 | 1560 | const | pub | OPEN_LINK_LABEL |
| 8 | 1562 | 1565 | const | - | NATIVE_SELECT |
| 9 | 1567 | 1599 | const | - | MOUSE_HELP |
| 10 | 1601 | 1611 | enum | pub | SelectKey |
| 11 | 1613 | 1622 | impl | - | impl SelectKey |
| 12 | 1624 | 1625 | const | - | SHELL_SPLIT |
| 13 | 1631 | 1654 | enum | pub | Context |
| 14 | 1656 | 1695 | enum | pub | Key |
| 15 | 1697 | 1706 | enum | pub | KeyMatch |
| 16 | 1708 | 1749 | enum | pub | When |
| 17 | 1751 | 1760 | enum | pub | FooterLine |
| 18 | 1762 | 1779 | struct | pub | Row |
| 19 | 1781 | 1788 | enum | pub | ExitKey |
| 20 | 1790 | 1798 | impl | - | impl ExitKey |
| 21 | 1800 | 1947 | enum | pub | Action |
| 22 | 1949 | 1982 | struct | pub | Cond |
| 23 | 1988 | 1997 | fn | pub | rows |
| 24 | 1999 | 2022 | fn | pub | resolve_in |
| 25 | 2024 | 2027 | fn | pub | resolve |
| 26 | 2029 | 2044 | fn | pub | palette_entries_in |
| 27 | 2046 | 2049 | fn | pub | palette_entries |
| 28 | 2051 | 2054 | fn | pub | row_holds |
| 29 | 2056 | 2071 | fn | pub | label_priority |
| 30 | 2073 | 2080 | fn | pub | palette_filtered_in |
| 31 | 2082 | 2088 | fn | pub | palette_filtered |
| 32 | 2090 | 2099 | fn | pub | palette_action_in |
| 33 | 2101 | 2105 | fn | pub | description_of |
| 34 | 2107 | 2114 | fn | pub | description_in |
| 35 | 2116 | 2135 | fn | - | description_with |
| 36 | 2137 | 2140 | fn | pub | palette_action |
| 37 | 2142 | 2149 | fn | - | key_matches |
| 38 | 2151 | 2174 | fn | - | when_holds |
| 39 | 2176 | 2189 | fn | - | action_for |
| 40 | 2195 | 3101 | mod | - | mod tests (cfg test) |

items: 40

## cli.rs

- path: `.skilled/crates/bots-tui/src/cli.rs`
- lines (wc -l): 1943
- first `#[cfg(test)]`: 938
- note: line 938 guards the `thread_local!` block that runs to 944, which is not a top-level item. The test module starts at 1290.

| # | First | Last | Kind | Vis | Name |
| --- | --- | --- | --- | --- | --- |
| 1 | 33 | 34 | static | - | CHAT_SEND_COUNT |
| 2 | 40 | 53 | struct | pub | Program |
| 3 | 55 | 63 | enum | - | Stop |
| 4 | 65 | 73 | struct | - | ReadOutput |
| 5 | 75 | 82 | struct | - | RefreshDocument |
| 6 | 84 | 95 | struct | - | RefreshPart |
| 7 | 101 | 224 | impl | - | impl Program |
| 8 | 226 | 235 | fn | pub | verb |
| 9 | 237 | 244 | fn | - | scope_word |
| 10 | 246 | 261 | fn | - | shell_word |
| 11 | 263 | 275 | fn | - | rerun_command |
| 12 | 277 | 287 | fn | - | command |
| 13 | 289 | 300 | fn | - | poll_step |
| 14 | 302 | 305 | fn | - | wait_for |
| 15 | 307 | 340 | fn | - | wait_with |
| 16 | 342 | 356 | fn | - | kill_tree |
| 17 | 358 | 419 | fn | - | read_output |
| 18 | 421 | 466 | fn | - | read_call |
| 19 | 468 | 493 | fn | pub | read |
| 20 | 495 | 593 | fn | pub | read_refresh |
| 21 | 595 | 606 | fn | - | parse_refresh |
| 22 | 608 | 615 | fn | - | missing_part |
| 23 | 617 | 640 | fn | - | part_read |
| 24 | 642 | 662 | fn | pub | chat_transcript |
| 25 | 664 | 685 | fn | pub | chat_transcript_in |
| 26 | 687 | 703 | fn | pub | chat_list |
| 27 | 705 | 802 | fn | - | write_call |
| 28 | 804 | 830 | fn | pub | answer |
| 29 | 832 | 853 | fn | pub | send_verb |
| 30 | 855 | 873 | fn | pub | send_verb_unbounded |
| 31 | 875 | 898 | fn | pub | answer_detached |
| 32 | 900 | 918 | fn | pub | send_verb_detached |
| 33 | 920 | 936 | fn | - | chat_stderr_path |
| 34 | 946 | 961 | fn | - | without_progress |
| 35 | 963 | 971 | fn | pub | chat_send |
| 36 | 973 | 1057 | fn | pub | chat_send_in |
| 37 | 1059 | 1097 | fn | pub | parse_payload |
| 38 | 1099 | 1108 | fn | pub | parse_transcript |
| 39 | 1110 | 1129 | fn | pub | parse_transcript_as |
| 40 | 1131 | 1148 | fn | pub | parse_conversations |
| 41 | 1150 | 1153 | fn | - | no_payload |
| 42 | 1155 | 1158 | fn | - | no_payload_for |
| 43 | 1160 | 1163 | fn | - | check_version |
| 44 | 1165 | 1175 | fn | - | check_version_for |
| 45 | 1177 | 1186 | fn | - | exit_line |
| 46 | 1188 | 1217 | fn | pub | run_helper |
| 47 | 1219 | 1226 | fn | pub | first_line |
| 48 | 1228 | 1251 | fn | pub | refusal_name |
| 49 | 1257 | 1268 | fn | pub(crate) | test_dir |
| 50 | 1270 | 1288 | fn | pub(crate) | test_program |
| 51 | 1290 | 1943 | mod | - | mod tests (cfg test) |

items: 51

