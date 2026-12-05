## Links: red
$ cargo test --locked --lib a_link_draws
  left: ["See [the handbook](https://example.com/docs) now"]
 right: ["See the handbook (https://example.com/docs) now"]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 551 filtered out; finished in 0.00s
$ cargo test --locked --test conversations markdown_link
the frame never drew "team handbook (https://example.com/docs)":
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.02s

## Next waiting key, answer and advance, bots order, bot click and keys, unseen count, footer lead: red
$ cargo test --locked --lib attention_tests
test update::attention_tests::a_landed_answer_moves_on_only_after_the_next_key ... FAILED
test update::attention_tests::an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown ... FAILED
test update::attention_tests::the_footer_leads_with_the_selected_rows_action ... FAILED
test update::attention_tests::alt_n_opens_the_next_waiting_item_from_anywhere ... FAILED
test update::attention_tests::the_bots_column_sorts_by_attention ... FAILED
test update::attention_tests::a_click_or_alt_j_k_selects_a_bot ... FAILED
thread 'update::attention_tests::a_landed_answer_moves_on_only_after_the_next_key' (277973163) panicked at src/update/attention_tests.rs:137:9:
thread 'update::attention_tests::an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown' (277973165) panicked at src/update/attention_tests.rs:218:5:
thread 'update::attention_tests::the_footer_leads_with_the_selected_rows_action' (277973167) panicked at src/update/attention_tests.rs:251:5:
  left: Some("Alt+1..4 tabs")
 right: Some("Enter answer")
thread 'update::attention_tests::alt_n_opens_the_next_waiting_item_from_anywhere' (277973164) panicked at src/update/attention_tests.rs:104:5:
  left: Chat
 right: Inbox
thread 'update::attention_tests::the_bots_column_sorts_by_attention' (277973166) panicked at src/update/attention_tests.rs:176:5:
thread 'update::attention_tests::a_click_or_alt_j_k_selects_a_bot' (277973162) panicked at src/update/attention_tests.rs:194:5:
  left: Some(BotId("alpha"))
 right: Some(BotId("gamma"))
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 555 filtered out; finished in 0.00s

## Notices by item id, failed kind, Kitty: red
$ cargo test --locked --test end_to_end notice tx_01 kitty a_new_item a_failed_run
test tx_01_without_the_flag_a_rise_posts_nothing ... ok
test tx_01_off_the_list_or_off_a_terminal_the_rise_rings_the_plain_bell ... ok
test tx_01_inside_tmux_the_notification_is_wrapped_for_tmux ... FAILED
test tx_01_a_rise_posts_one_osc9_naming_the_count_and_a_level_or_lower_count_posts_nothing ... FAILED
thread 'tx_01_inside_tmux_the_notification_is_wrapped_for_tmux' (277975036) panicked at tests/end_to_end.rs:315:5:
thread 'tx_01_a_rise_posts_one_osc9_naming_the_count_and_a_level_or_lower_count_posts_nothing' (277975035) panicked at tests/end_to_end.rs:275:9:
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 17 filtered out; finished in 0.00s
test a_new_item_posts_even_when_the_count_stays_level ... FAILED
thread 'a_new_item_posts_even_when_the_count_stays_level' (277975169) panicked at tests/end_to_end.rs:377:9:
  left: 0
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.00s
test a_failed_run_posts_only_with_the_failed_kind_on ... FAILED
thread 'a_failed_run_posts_only_with_the_failed_kind_on' (277975295) panicked at tests/end_to_end.rs:430:9:
  left: 0
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.00s
test kitty_gets_an_osc99_notice ... FAILED
thread 'kitty_gets_an_osc99_notice' (277975422) panicked at tests/end_to_end.rs:445:5:
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.00s

## Found by the first stub scenario runs

The first stub runs of three scenarios failed on the built binary, so each became a red case before its fix. The worker reports are under `.skilled/skills/.state/vibe-runs/c006/scen-<id>-stub-try1/stdout.txt`, gitignored.

- BOT-100: `Alt+N` opened `pb-ask-b`, the newer question, first. The inbox read lists the newest first and the walk followed it. The fix walks the waiting items oldest first by the time each was asked, and `alt_n_opens_the_next_waiting_item_from_anywhere` now reverses the inbox rows and still expects the oldest item.
- BOT-102: the `pb-note` run that ended while `pb-chat` was shown never drew `new` or `Activity (1)`, across 86 captures at 0.5 seconds. `pb-note` was first named by a status read after the first one, and the seen runs counted any newly named bot's run as seen. The fix counts only the first read's runs as seen, and `an_unseen_run_counts_on_the_activity_tab_until_its_bot_is_shown` now adds a bot in a later read and expects one unseen run.
- BOT-103: the byte count printed `asks=0 failed=1 count=0`. The two notices were `bots: pb-fail asks: Bot pb-fail failed with crash in run... (+1 more)` and `bots: pb-fail run failed`, so the runtime's failure notice rang as a question and hid `pb-ask`'s. The fix rings a failure notice as `run failed`, shared with the `--bell-failed` kind, and `a_failure_notice_rings_as_a_failed_run_beside_the_question` in `tests/end_to_end.rs` pins two notices.
- BOT-103, second stub run: the byte count printed `asks=1 failed=2 count=0`. The failure notice and the failed run's status row arrive on two different reads, so each rang `bots: pb-fail run failed`. The fix keeps the run ids a `run failed` notice has named, the failure notice's item id being its run's id. With that check switched off, `a_failure_notice_rings_as_a_failed_run_beside_the_question` failed with `left: 3, right: 2` and the bytes held `bots: pb-fail run failed` twice; with it on the test passes.

## The finish line on the Chat tab

The BOT-070 and BOT-075 stub runs showed the status row blank on the Chat tab after a send, with neither `✓ pb-chat done` nor `Activity read <age>`. Two causes, both confirmed in the code: the finish line was set only when an Activity read saw a run go from working to done (`store_read` in `update/reads.rs`), and `refresh` read Activity only while the Activity tab was shown. A chat send is a run that the stub ends in milliseconds, so no read ever saw it working. `the_finish_line_draws_on_the_chat_tab` in `src/update/attention_tests.rs` failed on both halves before the fix:

```text
thread 'update::attention_tests::the_finish_line_draws_on_the_chat_tab' panicked at src/update/attention_tests.rs:318:5:
""
thread 'update::attention_tests::the_finish_line_draws_on_the_chat_tab' panicked at src/update/attention_tests.rs:331:5:
[FetchRefresh { reads: [(Inbox, 1), (Status, 1)] }, Fetch { surface: Chat, bot: Some(BotId("alpha")), generation: 1 }]
```

The first panic is the status row's text after a send that exited 0. The second, reached once the send half was fixed, is the poll on the Chat tab issuing no Activity read. The fix names a send that exits 0 or 1 on the status row at once, and every tab now reads Activity in the same call as the inbox. The test passes.

The BOT-070 cli-pi run then held `✓ pb-chat done` about 8.8 seconds. A real model's run lasts long enough for an Activity read to see it working, so the send named the run when it returned and the next read named it again, restarting the five seconds. `a_finished_send_holds_its_window_once` failed before the fix with `left: Some(18000), right: Some(15000)` (`the read re-armed the line`). The fix keeps a held line that already names the same bot and outcome, and the test passes.
