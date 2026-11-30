# Review Evidence: Phase 3: screen-fixes

One Fable medium review read `git diff 1f9668be83d..3319487fdc8` against the REQ rows, the build goal's D-rows, this child's D-rows and the child-write bar, and found 0 P0, 2 P1 and 7 P2 with verdict `revise`. Each finding is fixed in its own commit after `3319487fdc8`, and each fix row names the test that fails when the fix is reverted. P2-8 reached `.skilled/bin/bots.cjs`, which the review raised as a follow-up for the CLI owner and the coordinator ruled into this unit, as deviation 11 of `implementation-summary.md` records, and P2-9 landed as two commits.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 3319487fdc8 | Whole-diff review of the build, with 0 P0, 2 P1 and 7 P2 | The row tests, then one test per finding below | yes | fable | medium | revise |
| 829217115ce | P1-1: the newer-messages marker takes two window rows whenever the transcript is scrolled, while the scroll clamp still stops at `len - rows`. The top of a transcript was unreachable and a window of one or two rows drew no message line after one Up press | `ui_11_page_up_to_the_limit_reaches_the_first_message` and `ui_11_a_short_scrolled_window_keeps_a_message_line` | yes | fable | medium | fixed |
| 95c03eba7be | P1-2: REQ-003 asks a timed-out answer to draw the exact `bots answer` command, but the command sat on the one status line that the status row and the overlay status field both clip to a row. The whole command showed only from about 160 columns | `io_16_f105_a_timed_out_answer_names_the_command_to_re_run` and `status_row_appends_the_rerun_only_when_it_fits` | yes | fable | medium | fixed |
| 6fee7fec53f | P2-3: the UI-13 notice `Removed <n> hidden characters before sending.` was cleared by the reply of the same send that drew it, though the rule says the next send that removes nothing clears it | `ui_13_enter_removes_a_zero_width_space_and_names_the_count` | yes | fable | medium | fixed |
| 5bf7e669a41 | P2-4: `Transcript` kept its container `#[serde(default, ...)]`, so a `chat --transcript --json` payload of `{}` still read as an empty conversation though D3 makes it an error | `io_16_f108_a_payload_without_its_envelope_key_is_an_error` | yes | fable | medium | fixed |
| 786b2e457a7 | P2-5: `PALETTE_LINES` was read by nothing, its value 4 no longer held of any frame and the design docs its comment named do not exist | None, a deletion | n/a | fable | medium | fixed |
| 5de5159491a | P2-6: no test failed when three rule boundaries moved: the composer frame threshold, the transcript floor and the one-row-body title guard | `ui_25_the_rules_start_at_a_body_of_six_rows`, `ui_06_a_long_draft_leaves_three_transcript_rows` and `io_32_f113_a_one_row_body_draws_no_pane_title` | yes | fable | medium | fixed |
| 677592b8c04 | P2-7: at 24x8 the picker drew only its title and no bot row, so the highlighted bot was not on screen and Enter chose blind | `io_06_f112_the_picker_windows_to_the_highlighted_bot` | yes | fable | medium | fixed |
| 75579ec3f80 | P2-8: `--bell` existed only on the binary, since the `bots ui` verb forwarded `--ascii` and `--mono` and nothing else, so the documented way to open the screen could not turn the bell on | `passes --bell when asked` in `cli-ui.vitest.ts` | yes | fable | medium | fixed |
| a0247936b26, 69c51031d4c | P2-9: the title was written only when the open count changed, and the count stays `None` until the first good inbox read, so the terminal kept the operator's old title while the screen ran | `ui_16_the_title_names_the_waiting_count_and_exit_restores_it` (pty) and `ui_16_the_title_reads_bots_before_any_read` | yes | fable | medium | fixed |
| 8113862c7fd | Summary record of the round 1 fixes and the two lib test flakes | None | n/a | fable | medium | recorded |

## Round 2

One Fable medium review re-read every round 1 fix commit, `3319487fdc8..8113862c7fd`, and found 0 P0, 2 P1 and 4 P2 with verdict `revise`. The orchestrator also settled the three-row window case the review noted and did not count. Each finding is fixed in its own commit, and each fix row names the test that fails when the fix is reverted.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 8113862c7fd | Re-review of every round 1 fix, with 0 P0, 2 P1 and 4 P2 | The round 1 rows above | yes | fable | medium | revise |
| 28e92a1ece7 | P1: the new `Re-run:` block took the last content line, so the cursor sat at the end of the last command line and a short panel scrolled the `answer` row off screen. The operator typed blind | The `io_16_f105` cursor assertion at 80x24 and the 60x14 assertion | yes | fable | medium | fixed |
| 46798ce0b48 | P1: a scrolled window of five rows never drew a message's text, only its label, because the two marker rows left three, which hold the earlier marker, a blank and one label. `msg-02` to `msg-04` could not be read at any scroll position | `ui_11_a_five_row_window_shows_every_message_text_while_scrolling` | yes, round 3 found it no longer fails after 237f9f22de9 | fable | medium | fixed |
| 738ae2baf02 | P2: a transcript that fits the window whole could be scrolled, because the clamp used `len - (rows - marker)` even when `len` was at most `rows`. One Up press replaced the last message text with the newer marker though nothing was above | `ui_11_a_transcript_that_fits_does_not_scroll` | yes | fable | medium | fixed |
| 8e7ecd1c282 | P2: `terminal-screen.md` still said the worker reports the timeout line and the `Re-run:` command as one line, though the line ends at `landed` and the prompt draws the command from its own field | None, docs | n/a | fable | medium | fixed |
| 5925b901f9a | P2: the fix range moved three `ARCHITECTURE.md` citations and made one sentence false, since `state.rs:483` and `app.rs:138` became doc comments and `app.rs:47` a blank line | None, docs | n/a | fable | medium | fixed |
| 679951e0e11 | P2: the `USER-GUIDE.md` re-run sentence said the prompt draws the command under the timeout line and that the whole command is on screen, though the panel draws it above its status field and a short panel pages to it | None, docs | n/a | fable | medium | fixed |
| aca19f2c69b, 237f9f22de9, 1df4c6476b7 | The window rule the orchestrator settled: no window ends on a label or a blank, so the three-row window the review notes left open now draws message text | `ui_11_every_window_and_scroll_step_draws_a_message_text` and `ui_12_a_short_window_keeps_the_working_line` | yes | fable | medium | fixed |
| 62fcf1037ca | The chat test README names the new tests | None, docs | n/a | fable | medium | fixed |
| b0f7045a0ee | Summary record of the round 2 fixes, deviations 13 and 14 and Known Limitation 4 | None | n/a | fable | medium | recorded |

## Round 3

A narrow Fable medium review re-read `b0f7045a0ee` against round 2 and found 0 P0, 0 P1 and 5 P2, verdict `pass`. Each P2 is fixed or recorded in its own commit. The two test pins were proved with the review's mutations: `3 | 5 => 1` put back to `3 => 1` fails `tests/chat/flow.rs:1048`, and the fit guard in `chat_window` removed fails `tests/chat/flow.rs:1164` at `n=2 rows=5 s=1`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| b0f7045a0ee | Narrow re-read of every round 2 fix, with 0 P0, 0 P1 and 5 P2 | The round 2 rows above, under eleven mutations | yes | fable | medium | pass |
| 4f4adc04d48 | P2: an unscrolled window of four or five rows dropped the working line and the stale note | `ui_12_a_four_and_five_row_window_keeps_the_working_line` at 80x16 and 80x17 | yes | fable | medium | fixed |
| ec239ed683f | P2: Known Limitation 4 did not cover a send in flight on a stale transcript at three and four rows | None, the summary | n/a | fable | medium | recorded |
| ec239ed683f | P2: no limitation named a message taller than the window, now Known Limitation 5 and a follow-up that needs a design decision | None, the summary | n/a | fable | medium | recorded |
| 960dc35e5d8 | P2: the five-row window test no longer failed with its fix reverted | `ui_11_a_five_row_window_shows_every_message_text_while_scrolling` checks the first Up draws both markers | yes | fable | medium | fixed |
| 66597c87d36 | P2: the fit guard in `chat_window` was not pinned on its own | `ui_11_every_window_and_scroll_step_draws_a_message_text` checks no newer marker over a transcript that fits | yes | fable | medium | fixed |
