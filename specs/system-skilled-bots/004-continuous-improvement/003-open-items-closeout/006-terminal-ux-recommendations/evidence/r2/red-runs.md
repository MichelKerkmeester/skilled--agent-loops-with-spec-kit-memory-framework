# Review r2 red runs

The two tests below were added first and run against the r1 head `3a4de7977da` before any code changed, with `cargo test --locked --lib -- a_send_leaves_another_run alt_j_keeps_its_order`. Both failed for the reason each finding names, then passed after the fix.

```text
running 2 tests
test update::attention_tests::alt_j_keeps_its_order_across_a_status_read ... FAILED
test update::attention_tests::a_send_leaves_another_run_of_its_bot_to_finish_on_its_own ... FAILED
failures:
---- update::attention_tests::alt_j_keeps_its_order_across_a_status_read stdout ----
thread 'update::attention_tests::alt_j_keeps_its_order_across_a_status_read' (282503920) panicked at src/update/attention_tests.rs:575:5:
assertion `left == right` failed
  left: ["w", "f", "w", "x", "y"]
 right: ["w", "f", "x", "y", "w"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
---- update::attention_tests::a_send_leaves_another_run_of_its_bot_to_finish_on_its_own stdout ----
thread 'update::attention_tests::a_send_leaves_another_run_of_its_bot_to_finish_on_its_own' (282503919) panicked at src/update/attention_tests.rs:516:5:
assertion `left == right` failed: the scheduled run's finish was taken for the send's
  left: Some(15000)
 right: Some(78000)
failures:
    update::attention_tests::a_send_leaves_another_run_of_its_bot_to_finish_on_its_own
    update::attention_tests::alt_j_keeps_its_order_across_a_status_read
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 566 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```
