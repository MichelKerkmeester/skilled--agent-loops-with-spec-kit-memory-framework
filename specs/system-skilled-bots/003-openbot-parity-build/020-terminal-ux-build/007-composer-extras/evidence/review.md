# Review Record

The build of 020.007 was reviewed by the coordinator's Opus 5.5 medium agent (Q127): round 1 returned REVISE, the fix round landed and the round 2 narrow re-check returned PASS, so the build row reads `pass`. Under Q127 the review criterion accepts a `fable` or an `opus` row at medium effort (ADR-005). Row 0's 020.006 fixes are recorded in 020.006's own `evidence/review.md` under Z2 round 1.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| build: row 0 and the rows TX-06, TX-15 and TX-28, `dc050492c92` to the handoff head | The coordinator's Opus medium review reads the diff from `7a7527a7b03` | opus | medium | pass |
| z2 r1: Opus medium review of the build from `7a7527a7b03` to `14d23044312` | REVISE, P0 0, P1 1, P2 6 | opus | medium | revise |
| P1-1: the editor handoff and the git listing cap passed with the code removed | `76c788cf0d8`, red first `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file` (red with no mode leave and with no input pause) and `tx_28_the_list_reads_git_ls_files_or_walks_the_folder` (red with no truncate), AC-002 and AC-003 evidence corrected | opus | medium | pass |
| P2-1: the file list's at-sign index went stale under a click or a failed send | `2138b29c1e8`, red first `tx_28_a_click_or_a_failed_send_closes_the_list_and_a_stale_index_inserts_nothing` | opus | medium | pass |
| P2-2: a queued line failed on another bot or conversation was dropped unseen | `efb7bc3f28d`, red first `tx_06_a_failed_send_names_a_queued_line_written_for_another_conversation`. The failed line itself still goes to any conversation of its bot, since the send result names no conversation | opus | medium | pass |
| P2-3: quitting with a queued line dropped it without a word | `87c7cfd3751`, red first `tx_06_the_quit_hint_names_a_queued_line_it_drops` | opus | medium | pass |
| P2-4: a Ctrl+C typed into a cooked-mode editor quit the screen, confirmed by the test | `8235bfab88f`, red first `tx_15_a_ctrl_c_in_the_editor_leaves_the_screen_up` (exit 130 before the fix) | opus | medium | pass |
| P2-5: the 200 cap is taken before narrowing | `01f84431019`, record only: ADR-004 names the D9 reading and leaves it to the operator, no code change | opus | medium | pass |
| P2-6: the git time limit and the per-conversation queued row passed with the rule removed, and the footer named keys the open list takes | `95ba2cb993b`, red first `tx_28_the_footer_offers_no_key_the_open_list_takes`, with `tx_28_a_git_past_the_limit_gives_no_files` (red with no limit) and `tx_06_another_conversation_draws_no_queued_line` (red with the row on every conversation) | opus | medium | pass |
| Q131 on question 36: a tab click switches the tab while the composer has focus and keeps the draft | `c9df1400737`, red first `tx_26_a_tab_click_from_the_focused_composer_switches_and_keeps_the_draft` | opus | medium | pass |
| z2 r2: narrow re-check of the fix round | PASS, P0 0, P1 0, P2 1 | opus | medium | pass |
| z2 r2 P2-1: a failed line written for another conversation of the same bot goes into the shown draft, and a queued line for elsewhere survives only as a status note | `4a6e2dd831f`, red first `tx_06_a_failed_line_returns_only_to_the_conversation_it_was_sent_from`: the send result carries its conversation and the failed line returns only to the draft of the bot and conversation it was sent from. Deferred here at first, as Known Limitations item 8 of `implementation-summary.md` names it | opus | medium | pass |
| Q132 on review P2-5: the cap applies to matches | `3f51fd3e7ca`, red first `tx_28_a_file_past_the_first_200_is_found_by_its_name` | opus | medium | pass |
| Q132 follow-up: the folder walk outside a repository gets the two-second limit, and goal D9 carries the Q132 reading | `2544a689d55`, red with the limit removed `data::tests::tx_28_a_walk_past_the_limit_gives_no_files` | opus | medium | pass |

The two Q132 rows were re-checked by the coordinator's diff read of `e5b7179c091..2a33a0037e2` on 2026-12-04, the precedent of a small follow-up round. `file_list_matches` takes at most `FILE_LIST_MAX` matches after the filter, the listing is no longer truncated, and `walk_files` returns `None` once its limit is spent, as `git_files` does. Each change has a test that goes red without it.
