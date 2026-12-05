# Review Record

The build of 020.006 was read by the coordinator's Opus 5.5 medium review (Q127). Under Q127 the review criterion accepts a `fable` or an `opus` row at medium effort (ADR-004). The build row below keeps its first reading, and the review's outcome is the round 1 table that follows. Row 0, the fixes of the 020.004 review, is recorded in 020.004's own `evidence/review.md` under Z2 round 3.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| build: row 0 and the rows TX-05, TX-12, TX-16, TX-18 and TX-22, `75622582fae` to the handoff head; TX-25 held (ADR-004) | The coordinator's Opus medium review reads the diff | opus | medium | open |

## Z2 round 1 and its fixes

The coordinator's Opus 5.5 medium Z2 review (`review-020-006-z2-r1.md` in the build state folder) read the build at `7a7527a7b03` and returned REVISE with P0 0, P1 1 and P2 7. The eight findings were built as row 0 of 020.007, in its worktree, each with a test that fails first. The coordinator's Opus 5.5 medium narrow re-check, part B of `review-020-007-z2-r1.md` in the same folder, read all eight fixed and closed with `006 fixes: PASS`, so each fix row reads `pass`. Under Q127 Opus medium is the review that counts.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| z2 r1: the build, `75622582fae` to `7a7527a7b03` | REVISE, P0 0, P1 1, P2 7 | opus | medium | revise |
| P1-1: a tab click left the transcript search or the viewer open on the new tab and swallowed its keys | `b1ea7842b6e`, red first `tx_16_a_tab_click_closes_the_search_and_the_viewer` | opus | medium | pass |
| P2-1: no selection in the viewer beside the bots sidebar | `a1e3a551b71`, red first `tx_18_a_drag_in_the_viewer_copies_its_line_beside_the_sidebar_too` at 140x40 | opus | medium | pass |
| P2-2: viewer clicks reached the hidden Chat pane and a viewer selection outlived `Esc` | `1a569a24188`, red first `tx_18_clicks_in_the_viewer_leave_the_chat_window_and_esc_clears_its_selection` | opus | medium | pass |
| P2-3: from the focused input the search gave the scroll keys and a paste to the composer | `e3321eed527`, red first `tx_16_from_the_focused_input_the_search_takes_the_paste_and_the_scroll_keys` | opus | medium | pass |
| P2-4: matches renumbered while replies landed | `7bfc01cda87`, red first `tx_16_matches_keep_their_place_while_replies_land` | opus | medium | pass |
| P2-5: `print` wrote a tab as `?` | `90f773f9747`, red first `tx_25_print_keeps_a_tab_and_masks_other_controls` | opus | medium | pass |
| P2-6: eight rules passed with the rule removed | `201b5312ca4`, six new tests, each red under its mutation (M1, M4, M5, M8, M9, M18); M7 and M17 held by the P2-3 and P2-1 tests | opus | medium | pass |
| P2-7: the implementation summary's file table named files that do not exist or did not change | `70ad92a5ac2`, the records commit: the table rewritten from each unit commit's `git show --stat` | opus | medium | pass |
| z2 r1 narrow re-check: the eight fixes | PASS, eight of eight fixed (review-020-007-z2-r1.md part B) | opus | medium | pass |
