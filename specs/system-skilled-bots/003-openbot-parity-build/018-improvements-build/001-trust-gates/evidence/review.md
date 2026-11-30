# Review Evidence: Phase 1: trust-gates

One Fable medium review read `git diff 91571882eb4..1058461cc7d` against the REQ rows, the build goal's D1 to D7, this child's D-rows and the child-write bar. The coordinator relayed the result: 0 P0, 3 P1 and 8 P2, verdict `revise`. Each finding is fixed in a commit that follows `1058461cc7d`, except P2-10, which the close records. P2-4 changed a printed line under the frozen D1, so it waited on the operator, who chose a start-specific reply on 2026-11-30 (Q044 in the parent decision-record). Each fix row names the test that proves it and whether that test fails when the fix is reverted.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| 1058461cc7d | Whole-diff review of the build, with 0 P0, 3 P1 and 8 P2 | The row tests of S1, then one test per finding below | yes | fable | medium | revise |
| 133df971b40 | P1-1: the shown-before-sent guard of a digit and of `Enter` had no test | `ui_05_a_digit_on_a_hidden_row_moves_the_cursor_and_sends_nothing` fails with `row_shown` forced true in the `Pick` arm, and `ui_04_enter_on_a_partly_shown_row_pages_and_sends_nothing` fails with it forced true in the `PickRow` arm | yes | fable | medium | fixed |
| 133df971b40 | P1-2: `PgUp`, the `↑n` and `↓n` counts and the cursor drop on paging had no test | `ui_04_a_long_question_with_twelve_options_pages_and_picks_the_last_option` fails with `PgUp` a no-op and with the counts forced to 7, `long_question_wraps_and_counts_hidden_lines` fails with the counts forced to 7, and `ui_04_paging_a_cursor_row_out_of_view_drops_the_cursor` fails when `page_view` keeps the cursor | yes | fable | medium | fixed |
| 5a0f6ecd300 | P1-3: the ARCHITECTURE.md module table missed the `dispatch` import of `request-record` | None, docs. `rg -c 'runtime/lib/dispatch.ts:26-37' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints `1` | n/a | fable | medium | fixed |
| 887087b19fa | P2-4: a refused chat run start was answered `M14`, which says an answer was not recorded | `queues no request and replies M24` fails when Telegram sends `M14`, `gives a host with no roster the no-roster reply on a run start` fails when it sends `M24` for both verdicts, and `still answers an answer from an actor off the roster with M14` fails when the answer path sends `M24` | yes | fable | medium | fixed |
| ec64f31de93 | P2-4, docs: D1 amended under Q044, the `M24` catalogue row and golden file, and every page that named the run-start reply | None, docs. `rg -n 'reply M14, no run' .skilled/skills/system-skilled-bots` prints nothing | n/a | fable | medium | fixed |
| c1b6378312b | P2-5: the roster gate ran after the address check, so an actor off the roster could tell a defined bot id from an undefined one | `gives an actor off the roster the same reply for a bot id this host runs and one it does not` and the conformance `botDefined(` order assertion fail with the address check first | yes | fable | medium | fixed |
| 808c5aeca2a | P2-6: `requestSource` had no production caller, so a later runner wiring could let a request named `answer` skip the label | `WF-01 a queued run request whose source is answer still reaches the bot wrapped` fails when the runner passes the request's own source | yes | fable | medium | fixed |
| 133df971b40 | P2-7: `src/README.md` said `state.rs` imports only `keys.rs`, `model.rs` and `theme.rs` | None, docs. The sentence now names `view/overlay.rs` and the reason | n/a | fable | medium | fixed |
| 5a0f6ecd300 | P2-8: the `terminal-screen.md` answer key table kept the old `1` to `9` row | None, docs. `rg -n 'The option at that position' .skilled/skills/system-skilled-bots` prints nothing | n/a | fable | medium | fixed |
| 5a0f6ecd300 | P2-9: the `--ascii` exception list named only two strings | None, docs. Line 249 of `terminal-screen.md` names every overlay string drawn the same under `--ascii` | n/a | fable | medium | fixed |
| 133df971b40 | P2-11: two section banners in `view/overlay.rs` carried the number 4 | None, a comment. The banners run 1 to 5 | n/a | fable | medium | fixed |
| n/a | P2-10: CHK-024 named sixteen files and the commit touched more | None. The deviation row in `implementation-summary.md` names every extra file by reason | n/a | fable | medium | recorded |

## Round 2

One Fable medium review re-read `git diff 1058461cc7d..ec64f31de93`. The coordinator relayed the result: 0 P0, 0 P1 and 1 new P2, verdict `pass`. Every round 1 mutation it re-ran was killed, except one: the two reply arms swapped in `channel-slack.ts` passed every test. That P2 is fixed in `f49e759b007`. The coordinator sends a narrow Fable re-check of that one commit at the close.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|---|---|---|---|---|---|---|
| f49e759b007 | P2: the conformance test checked only that both reply names sat between the gate and the enqueue, so swapped arms passed | `IO-02 every chat transport asks the roster gate before it queues a run` fails on `slack` with the arms swapped, and passes once the file is restored (`cmp` exit 0) | yes | fable | medium | fixed |
| ec64f31de93 | Re-review of every round 1 fix, with 0 P0 and 0 P1 | The fix rows above, re-run in a scratch copy | yes | fable | medium | pass |
