# Review Record

The pre-review ran on Opus 5.5 high under operator decision Q049, and round one ran on Fable 5.2 medium. Each finding is fixed in its own commit, and each code or test fix carries a test that fails when the fix is reverted or its mutant is applied. The orchestrator ran every proof below and restored the file each time. The re-review of the round one fixes is still to come.

## Pre-review

The pre-review read the crate wave at `62d9a1579d8` and returned VERDICT revise with 3 P1 and 6 P2. Its probes ran in a scratch copy that was removed afterwards. The review is `.skilled/skills/.state/openbot-build/prereview-018-009.md`. Commit `6e224e277c2` then recorded the fixes in the implementation summary. It is upkeep, not a finding.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 62d9a1579d8 | Whole-diff pre-review of the crate wave, with 3 P1 and 6 P2 | The row tests, then one test per finding below | Yes | opus | high | revise |
| a9312c6898e | pre P1-1: `Ctrl+Z` stopped the screen's own process alone and stopped an orphaned session with `SIGSTOP` | `ui_32_ctrl_z_stops_a_launcher_parent_with_the_screen` and `ui_32_an_orphaned_screen_keeps_running_after_ctrl_z` in `tests/pty_smoke.rs` | Yes. `raise` in place of the group stop fails the first, and the old `SIGSTOP` branch fails the second | opus | high | pass |
| f8cf5a5a60a | pre P1-2: the menu's `run` verb held the one worker under the 30 second write deadline | `io_12_run_outlives_the_write_deadline` and `io_12_a_read_behind_a_run_is_answered_first` | Yes. A deadline on the unbounded call fails the first, and routing `run` through the worker fails the second | opus | high | pass |
| 18c1bc1ed4b | pre P1-3: a drill-in under a hidden filter opened another bot's prompt | `io_25_drill_under_an_inbox_filter_opens_its_own_item` and `io_25_drill_from_a_routine_clears_the_activity_filter` | Yes. Removing the two filter clears fails both | opus | high | pass |
| 6fc0e859087 | pre P2-4: the repaint asked the terminal for its cursor | `ui_32_a_terminal_that_never_answers_still_gets_its_frame_back` | Yes. `Terminal::clear` in place of the repaint fails it | opus | high | pass |
| 10ab712f8db | pre P2-5: a resume lost the terminal title | The title assertion in `ui_32_ctrl_z_stops_the_screen_and_a_continue_redraws_it` | Yes. Removing the title write fails it | opus | high | pass |
| c071fd5e782 | pre P2-6: a menu confirm sent while its line was clipped | `io_12_a_confirm_line_that_does_not_fit_sends_nothing` and `io_12_a_long_confirm_line_wraps_in_the_full_panel` | Yes. Removing the fit guard fails the first, and an unwrapped panel line fails the second | opus | high | pass |
| a63fe0f6685 | pre P2-7: the refused list read and the lenient list payload had no test | `io_33_a_refused_list_draws_its_line` and `io_33_chat_list_tolerates_missing_and_unknown_keys` | Yes. Dropping the status line fails the first, and dropping either payload default fails the second | opus | high | pass |
| 8352d6c3245 | pre P2-8: the filtered menu frame still drew the old palette | The frame pinned in the `frames!` snapshot table, `palette_filtered_80x24` and `palette_filtered_120x40` | Yes. The old frame fails both | opus | high | pass |
| d1595c383f5 | pre P2-9: the Files Changed rows read Planned for files the crate wave built | None, docs | Not applicable, docs. Strict validation prints `RESULT: PASSED` | opus | high | pass |

## Round one

The Z2 review read the build at `c0aaf753bd9` and returned VERDICT revise with 2 P1 and 8 P2 and no P0. It killed 49 of 54 mutants with no compile error among them. The review is `.skilled/skills/.state/openbot-build/review-018-009-r1.md`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| c0aaf753bd9 | Whole-diff review of the build after the surface wave, with 2 P1 and 8 P2 | The row tests, then one test per finding below | Yes | fable | medium | revise |
| f118ebf1493 | r1-1 P1: `bots enable` and `bots disable` treated `daemon:` and `tunnel:` ids as bots and refused them with no bot | `IO-13 channel list shows each listener` case `routes enable and disable of a daemon or tunnel id to its job, and names the install when none is installed` in `cli-channel.vitest.ts` | Yes. Restoring the drain and listener test fails it with `expected 'bots: no bot daemon:signal at ...' to contain 'bots: no daemon:signal job is install...'` | fable | medium | pass |
| ef73591c701 | r1-2 P1: 178 citations on doc lines the build left alone named other code | None, docs | Not applicable, docs. Each of the 213 moved numbers was checked against the line its doc line was written against: 211 name the same text and 2 name the same statement the build rewrote, the `isJobOnly` line and the `rerun_command` line. The review's `cite3.py`, run with the changed-file list taken from `git diff --name-only 37c5629df9a..HEAD`, prints `stale on untouched doc lines 0`. With the list it was written with it prints 50, because `refusals.md`, `records.md`, `answer-seam.md` and `versioning.md` were not yet on it, so it reads a moved number against the old file | fable | medium | pass |
| ba2833c4800 | r1-3 P2: a drill from a needs-you row opened the bot's newest open item, not the oldest | `io_25_drill_with_two_open_items_opens_the_oldest` | Yes. Restoring `.find` fails it at `tests/render_keys.rs:1439` | fable | medium | pass |
| 91c88e7496e | r1-4 P2: `lastMessageAt` was the file's last line, not its newest message | `IO-33 conversation list` case `reports the newest message by time, not the last line` | Yes. Restoring the last-line read fails it | fable | medium | pass |
| f26fea3524b | r1-5 P2: the list's name tie-break and its safe-name skip had no test | `IO-33 conversation list` cases `breaks a tie in time by name` and `leaves out a file whose name is not a safe name` | Yes. Swapping the tie-break fails the first, and removing the skip fails the second. Deleting the tie-break outright still passes on this file system, because it lists `a.jsonl` before `b.jsonl` and the sort is stable | fable | medium | pass |
| 0c5487c2b59 | r1-6 P2: the worker's named conversation read was not pinned | `io_33_the_worker_reads_the_named_conversation` in `src/data.rs` | Yes. Reading the bot's own transcript in its place fails it | fable | medium | pass |
| 7fed9f64232 | r1-7 P2: a verb taken ahead of reads and a verb queued at quit were not pinned | `io_12_first_write_takes_a_verb_ahead_of_a_read` and `io_12_a_pause_queued_at_shutdown_still_runs` in `src/data.rs` | Yes. Dropping `Job::Verb` from `first_write` fails the first, and dropping the detached send in `abandon` fails the second | fable | medium | pass |
| 348458ec72a | r1-8 P2: the empty-list case checked a file the list never writes | `IO-33 chat --list` case `a bot with no conversation prints an empty array and creates nothing`, now a snapshot of the state tree | Yes. A list that makes a folder under the state root fails the new form, and the old form passed it | fable | medium | pass |
| bc8f69caed7 | r1-9 P2: six comments still called the menu the command palette | None, docs | Not applicable, docs. `rg -n 'command palette' .skilled/crates/bots-tui/src` prints nothing | fable | medium | pass |
| c76c8839a27 | r1-10 P2: three Files Changed rows read Planned and the status change had no row | None, docs | Not applicable, docs. Strict validation prints `RESULT: PASSED` | fable | medium | pass |

## Round two re-review

The narrow re-review read the fixes at `3a3a70d9488` and returned VERDICT pass with no finding. Every code and test fix failed its test when reverted, the 182 moved citations checked out against their blame commits, and npm, cargo, clippy and route sync all exited 0. The review is `.skilled/skills/.state/openbot-build/review-018-009-r2.md`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 3a3a70d9488 | Narrow re-review of the ten round one fixes, no finding | The ten fix tests above, each reverted again | Yes, all six code and test fixes | fable | medium | pass |

## Post-merge follow-up round one

The Opus high review read the hang-up follow-up at `bb678f9b3a5` and returned VERDICT revise with 1 P1 and 2 P2 and no P0. The fix itself held: the timed wait, the idle cost and the bounded test all checked out. The review is `.skilled/skills/.state/openbot-build/review-018-009-fu1-r1.md`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| bb678f9b3a5 | Whole-diff review of the hang-up follow-up, with 1 P1 and 2 P2 | The follow-up's pty cases, then one test per finding below | Yes | opus | high | revise |
| dd1ef5ad360 | fu1-r1 P1: the hang-up case passed without the timed wait, because it hung up before the start-up reads landed and accepted any exit code | `hangup_the_screen_exits_when_its_terminal_hangs_up`, now with stderr off the terminal, a 1 s settle and exit code 129 | Yes. With the timed wait undone it fails at the 3 s deadline in 6 of 6 runs and leaves no `bots-ui` behind, and with the wait it passes in 6 of 6 | opus | high | pass |
| 427b2494608 | fu1-r1 P2-1: after a hang-up the screen exited 101 through a panic in ratatui's terminal drop, not 129 | `hangup_with_stderr_on_the_terminal_still_quits_with_the_hangup_code` | Yes. The plain terminal drop fails it with exit 101 in 6 of 6 runs, and the guard passes in 6 of 6 | opus | high | pass |
| 274188860b4 | fu1-r1 P2-2: the two app tests that run the main loop could take the signal the terminal signal test raised | None, the race is latent | Not applicable. Both tests now take the crate-level `TEST_LOCK` the signal test holds, and the lib suite passes 174 of 174 | opus | high | pass |

## Post-merge follow-up round two re-review

The narrow Opus high re-review read the round one fixes at `f13fcfab153` and returned VERDICT pass with one P2. AC-028 promised exit code 129 for any hang-up, but a hang-up while a start-up read reply is still in flight exits 1 in 12 of 12 runs with no settle, because the late reply fails its draw on the dead terminal. REQ-023 promises only the exit within 3 s, which holds. The coordinator chose the wording fix over a code fix.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| f13fcfab153 | Narrow re-review of the three round one fixes, with one P2 | The round one fix tests above | Yes, as round one records for the P1 and P2-1 fixes | opus | high | pass |
| 21216c84b5a | fu1-r2 P2: AC-028 promised code 129 for a hang-up with a read reply still in flight, which exits 1 | None, docs | Not applicable, docs. AC-028 now promises 129 only when no read reply is still in flight, limitation 4 records the exit 1 and strict validation prints `RESULT: PASSED` | opus | high | pass |
