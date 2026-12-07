# Review Record

The build, diff `e4d7ed57a92..7aa94f3d88c`, was read by a Fable 5.2 medium review (Z2 round 1) at `7aa94f3d88c`. It returned VERDICT pass with 0 P0, 0 P1 and 6 P2, and named one finding outside the diff, the fake CLI's fd probe flake (F-1). The review is `.skilled/skills/.state/openbot-build/review-020-004-z2-r1.md`. The Chat tab's `d` (ADR-003, question #26) and a click on a list row (ADR-006, question #27) are held for the operator and were not counted. Each finding has a `z2-` row below with its fix commit, each a new commit on the integration head `eb2f8d7076d`. The narrow Fable re-review of fix round 1 (Z2 round 2, below) found all seven resolved, so the seven rows read `closed`.

| Finding | Fix in round 1 | Model | Effort | Verdict |
|---------|----------------|-------|--------|---------|
| build: the build diff `e4d7ed57a92..7aa94f3d88c`, Z2 round 1, VERDICT pass with 0 P0, 0 P1 and 6 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-004-z2-r1.md`. Its findings and fix commits are the rows below | fable | medium | pass |
| z2-F-1, outside the diff: the fake CLI's fd probe reads `open` for a null stdout when another process stats the same `/dev/fd/N` | `8747baaf4ed`: the three probes in `tests/fixtures/bots` call `fd_is_null`, which tries five times and takes `null` from any try. Stress in scratch beside six processes that stat `/dev/fd/1`: before, 90 false `open` of 1,500; after, 1 of 4,500; a real pipe read `open` 300 of 300. The assertions and the tests are unchanged | fable | medium | closed |
| z2-P2-1 P2: the wheel and the click act without `--mouse` | `0da2743b50f`: `on_wheel` and `on_click` return at once while `state.mouse` is off. Red first, `tx_26_the_wheel_and_the_click_do_nothing_without_the_flag` failed with "the wheel moved the list" | fable | medium | closed |
| z2-P2-2 P2: the crumb takes the header's right-hand text and the tab labels on a narrow terminal | `1c4ede9573f`: the bar's form is chosen without the crumb, and the crumb draws only where that form still fits it. Red first, `tx_24_the_crumb_never_costs_the_bar_its_labels_or_right_hand_text` failed at 40 columns with `4 bots` lost. No golden frame changed | fable | medium | closed |
| z2-P2-3 P2: the detail context stays after its row is gone | `3025dfb11af`: `detail_open` reads the flag and a selected row, and `stack_of` and `on_wheel` use it. Red first, `tx_03_the_detail_closes_its_context_when_its_row_is_gone` read `[Detail]` after an empty read. `1c8135f144f` moves `every_bound_label_is_drawn` onto a selected row, red on `3025dfb11af` in a full `render_keys` run | fable | medium | closed |
| z2-P2-4 P2: eight behaviours pass their row's test with the behaviour removed | `94e23f50712`: each of the eight has a case, and each case failed under its scratch mutation (exit 101, 1 failed) and passed unmutated: the Inbox and Routines detail pages, `DrillBack` restoring the row, the `bot` command dropping the origin, the wheel under a detail and under a prompt, capture after a stop (through `enter_all`, split out of `suspend`) and `State::mouse` from the options in an `App` | fable | medium | closed |
| z2-P2-5 P2: records and one guide sentence behind the build | the records commit of fix round 1: the summary's deviations, verification and limitations are rewritten from the diff, `terminal-screen.md` lists `Enter open` and `d detail` as the menu does, ADR-002 names question #28, and AC-006 stays `Unmet` on question #27 | fable | medium | closed |
| z2-P2-6 P2: three small edges | `f17f11ae48c`: the menu leaves `Ctrl+C exit` and `Ctrl+D exit` out (ADR-009). Red first, `tx_14_the_menu_lists_no_exit_key` listed both. The uncut long detail page and the dead click cells are under Known Limitations | fable | medium | closed |

## Z2 round 2

The narrow re-review, range `8747baaf4ed^..29776d44624`, was read by Fable 5.2 medium at `29776d44624`. It returned VERDICT pass with 0 P0, 0 P1 and 2 P2: the six round-1 findings and the flake are resolved, and two new P2 items were named. The review is `.skilled/skills/.state/openbot-build/review-020-004-z2-r2.md`. Both items were fixed in the close-up, each a new commit after merging `origin/system-skilled-bots` at `f7889a29165`.

| Finding | Fix in the close-up | Model | Effort | Verdict |
|---------|---------------------|-------|--------|---------|
| round 2: the fix round `8747baaf4ed^..29776d44624`, VERDICT pass with 0 P0, 0 P1 and 2 P2, every round-1 row resolved | The review is `.skilled/skills/.state/openbot-build/review-020-004-z2-r2.md`. Its two findings and fix commits are the rows below | fable | medium | pass |
| z2-N-1 P2: the detail flag outlives its row, so the page reopens unasked on the next selection, on this tab or another | `db698af4441`: `reconcile_selection` clears `state.detail` when the active tab is left with no selected row. Red first, `tx_03_the_detail_closes_its_context_when_its_row_is_gone` failed at its new flag check, and with that check removed its new Inbox check failed alone (left `[Detail]`, right `[Inbox, List]`) | fable | medium | fixed, the coordinator's narrow check pending |
| z2-N-2 P2: five back-to-back probe tries can sit inside one collision burst | `5ea7fb0f1d1`: `fd_is_null` sleeps 10 ms after a failed try. No red run, as the review's own stress gave 0 false reads with and without it; `bash -n` passes and a real pipe still reads `open` | fable | medium | fixed |

## Z2 round 3

The Opus medium review of the reopened rounds 1, 2A and 2B (Q127), range `ea6e3c7a33a..29c3c0dda40`, returned REVISE with 0 P0, 1 P1 and 6 P2. The review is `.skilled/skills/.state/openbot-build/review-020-004-reopened-z2-r1.md`. Every finding was fixed as a new red-first commit in the 020.006 worktree, with the readings in ADR-021.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| round 3: the reopened rounds, REVISE with 0 P0, 1 P1 and 6 P2 | The seven rows below | opus | medium | revise |
| z2r3-P1-1 P1: Cmd-click on a wrapped link opens a cut-off URL | `75622582fae`: each wrapped line records its join and the link lookup carries a run across a cut. Red first, `tx_26_a_modified_click_on_either_half_of_a_wrapped_link_opens_it_whole` opened `.../until/it/wra` at 80x24 | opus | medium | closed |
| z2r3-P2-1 P2: a selection survives a read that moves the text under it | `4c4ff90cf9b`: the selected text is compared across a read. Red first, `tx_26_a_read_that_moves_the_text_under_a_selection_clears_it` kept the selection | opus | medium | closed |
| z2r3-P2-2 P2: four selection rules pass with the rule removed | `17af40973d6`: the drag test walks the wheel, a tab change, a resize and a multi-click without capture; each failed under its own mutation of `src/state.rs` | opus | medium | closed |
| z2r3-P2-3 P2: a double-click on wide text selects one character | `d460ccca61c`: the cell after a wide character reads as that character. Red first, `selection::tests::tx_26_a_word_of_wide_text_is_taken_whole` took `中` | opus | medium | closed |
| z2r3-P2-4 P2: a drag copy of wrapped text carries the row breaks | `aeb708572f4`: a transcript copy joins wrapped lines and leaves facts lines out. Red first, `tx_26_a_drag_over_wrapped_turns_copies_the_message_text` held the breaks and `hello · now` | opus | medium | closed |
| z2r3-P2-5 P2: inside tmux over SSH the toast claims OSC 52 | `0dd7221f22e`: `load-buffer -w`, no OSC 52 inside tmux, a fallback without `-w`, OSC 52 worded as sent. Red first, three `clipboard::tests`. The tmux behaviour is read from its manual, not run | opus | medium | closed |
| z2r3-P2-6 P2: keys typed before the first status read are dropped | `9d5ee7b4b0b`: a typed character waits in the draft until the read focuses the composer. Red first, `tx_26_keys_typed_before_the_first_read_land_in_the_draft` read `""` | opus | medium | closed |

## Z2 round 3, narrow check

The coordinator's narrow check of the seven round 3 fix commits and their records commit (Q127), range `75622582fae..9d5ee7b4b0b` and `464e5965a55`, was read by Opus 5.5 medium at `3ac3903f725`. It returned REVISE with 0 P0, 1 P1 and 3 P2: every round 3 finding held under its mutation, so the seven rows above read closed, and the check named four new items. The review is `.skilled/skills/.state/openbot-build/review-020-004-reopened-narrow-r2.md`. Each item was fixed as a new commit in the 020.006 worktree.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| narrow r2: the round 3 fixes, REVISE with 0 P0, 1 P1 and 3 P2, every round 3 finding held | The four rows below | opus | medium | revise |
| n2-P1-1 P1: with no bots or a failed first status read, every typed key goes into a hidden draft | `2e5743cf3f9`: the start-up typing window ends when the first status read lands, ok or failed. Red first, `tx_26_a_first_read_with_no_bot_or_a_failure_ends_the_early_typing` read "no bot: r asked for no status read: []" | opus | medium | fixed, the coordinator's narrow check pending |
| n2-P2-1 P2: a link glued to CJK text opens nothing | `a41b263d28e`: the link starts at the last `http://` or `https://` at or before the clicked cell. Red first, `selection::tests::tx_26_a_link_glued_to_wide_text_opens_from_its_own_cells` gave None for `请看https://example.com/x/y` | opus | medium | fixed, the coordinator's narrow check pending |
| n2-P2-2 P2: the `?` and `/` first-key carve-out is not held | `ae5a87dd755`: `tx_26_question_mark_and_slash_first_open_help_and_the_menu_before_the_read`, red by mutation (the carve-out matching another key read "? opened no help") | opus | medium | fixed, the coordinator's narrow check pending |
| n2-P2-3 P2: ADR-020 and the selection module's doc claim other than the code | `cd3d593d7e5`: ADR-020's chosen row and consequences say a copy joins the wrapped rows (amended by ADR-021), and the module doc says a copy pastes as it reads on screen | opus | medium | fixed, the coordinator's narrow check pending |
